//! Camada de transporte HID: EVision V2 (writes) + TG (feature reports).
use hidapi::HidApi;
use std::sync::{Mutex, MutexGuard};

pub const VID: u16 = 0x320F;
pub const PID: u16 = 0x5016;

pub struct Keyboard {
    dev: hidapi::HidDevice,
    pub profile: u8,
    lock: Mutex<()>,
}

impl Keyboard {
    pub fn open() -> Result<Keyboard, String> {
        let api = HidApi::new().map_err(|e| format!("HidApi: {e}"))?;
        let paths: Vec<_> = api
            .device_list()
            .filter(|d| d.vendor_id() == VID && d.product_id() == PID)
            .collect();
        let dev = paths
            .iter()
            .find(|d| d.path().to_string_lossy().to_uppercase().contains("COL04"))
            .ok_or("Col04 nao encontrado")?;
        let device = api.open_path(dev.path()).map_err(|e| format!("open Col04: {e}"))?;
        Ok(Keyboard { dev: device, profile: 0, lock: Mutex::new(()) })
    }

    fn lock(&self) -> MutexGuard<'_, ()> {
        self.lock.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn pkt(cmd: u8, size: u8, off: u16, data: &[u8]) -> Vec<u8> {
        let mut buf = vec![0u8; 64];
        buf[0] = 0x04;
        buf[3] = cmd;
        buf[4] = size;
        buf[5] = (off & 0xFF) as u8;
        buf[6] = (off >> 8) as u8;
        let n = data.len().min(56);
        buf[8..8 + n].copy_from_slice(&data[..n]);
        let s: u32 = buf[3..].iter().map(|&b| b as u32).sum();
        buf[1] = (s & 0xFF) as u8;
        buf[2] = ((s >> 8) & 0xFF) as u8;
        buf
    }

    pub fn query(&self, cmd: u8, size: u8, off: u16, data: &[u8]) -> Option<Vec<u8>> {
        let _g = self.lock();
        let pkt = Self::pkt(cmd, size, off, data);
        if self.dev.write(&pkt).is_err() {
            return None;
        }
        let t0 = std::time::Instant::now();
        let mut buf = [0u8; 64];
        while t0.elapsed().as_secs_f64() < 0.4 {
            match self.dev.read_timeout(&mut buf, 50) {
                Ok(n) if n > 0 => {
                    if buf[3] == cmd {
                        return Some(buf[..n].to_vec());
                    }
                }
                _ => std::thread::sleep(std::time::Duration::from_millis(10)),
            }
        }
        None
    }



    pub fn write_config(&self, mode: u8, bright: u8, speed: u8, direction: u8, rgb: (u8, u8, u8)) {
        let cfg = [mode, bright, speed, direction, 0, rgb.0, rgb.1, rgb.2];
        self.query(0x01, 0, 0, &[]);
        self.query(0x06, 8, 1 + self.profile as u16 * 0x40, &cfg);
        self.query(0x02, 0, 0, &[]);
    }

    /// Write cru (sem esperar resposta): DIRECT nao responde, entao query()
    /// esperava 0,4 s por bloco e o frame ficava ~1,2 s (teclado piscava).
    pub fn write_raw(&self, cmd: u8, size: u8, off: u16, data: &[u8]) {
        let pkt = Self::pkt(cmd, size, off, data);
        let _g = self.lock();
        let _ = self.dev.write(&pkt);
    }

    pub fn send_frame(&self, frame: &[u8]) {
        // Frame DIRECT sem a rodinha: os bytes 51..62 (LEDs 17-20) nunca sao
        // enviados; o firmware mantem o estado proprio da rodinha.
        // O trecho inicial (51 bytes) vai em 2 chunks de 26/25 (um chunk de
        // exatamente 51 bytes travava a escrita HID).
        let mut off = 0usize;
        while off < 51 {
            let end = (off + 26).min(51);
            self.write_raw(0x12, (end - off) as u8, off as u16, &frame[off..end]);
            off = end;
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        off = 63;
        while off < frame.len() {
            let end = (off + 56).min(frame.len());
            let chunk = &frame[off..end];
            self.write_raw(0x12, chunk.len() as u8, off as u16, chunk);
            off = end;
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }

    /// Grava as cores atuais no firmware (comando 0x09), para o efeito ficar
    /// persistido: quando o modo direto faz timeout (app fechado), o teclado
    /// volta para as cores gravadas em vez de apagar. Capturado do programa
    /// original ao fechar: 378 bytes em blocos de 56 (offsets 0,56,...,336),
    /// sem begin/end e sem 0x06.
    pub fn save_colors(&self, frame: &[u8], bright: u8) {
        // Teste E: grava config valida (modo 0) antes das cores. Sem isso, ao
        // pressionar uma tecla o firmware recarrega o estado gravado, ve o modo
        // invalido (0x13 escrito na abertura) e cai no padrao de fabrica.
        self.query(0x01, 0, 0, &[]);
        let cfg = [0u8, bright, 0, 0, 0, 255, 60, 0];
        self.query(0x06, 8, 1 + self.profile as u16 * 0x40, &cfg);
        let mut off = 0usize;
        while off < frame.len() {
            let end = (off + 56).min(frame.len());
            self.write_raw(0x09, (end - off) as u8, off as u16, &frame[off..end]);
            off = end;
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        self.query(0x02, 0, 0, &[]);
        // 0x13 (LiveEnd): foi ele que fez as cores persistirem no fechamento.
        self.query(0x13, 0, 0, &[]);
    }
}