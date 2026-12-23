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

    /// Grava o estado no firmware ao fechar. Layout do bloco de efeito (cmd
    /// 0x06, confirmado na engenharia reversa estatica do TK50S.dll e na
    /// captura frida_out12 do OEM): buf[7]=0x55 (magic), buf[8]=regiao,
    /// buf[9]=modo de firmware (5 = Fixo/estatico), buf[10]=velocidade,
    /// buf[11]=max(0,4-brilho), buf[12]=param, buf[13]=flag, buf[14..16]=RGB.
    /// Sem 0x09 (e o mapa de teclas, nao cores) e sem 0x01/0x02.
    pub fn save_colors(&self, rgb: (u8, u8, u8)) {
        let mut pkt = [0u8; 64];
        pkt[0] = 0x04;
        pkt[3] = 0x06;
        pkt[4] = 56;
        pkt[5] = 0;
        pkt[6] = 0;
        pkt[7] = 0x55;
        pkt[8] = 0; // regiao 0
        pkt[9] = 5; // modo Fixo/estatico
        pkt[10] = 4; // velocidade (como o OEM)
        pkt[11] = 4; // max(0, 4-brilho) (como o OEM)
        pkt[12] = 0;
        pkt[13] = 0;
        pkt[14] = rgb.0;
        pkt[15] = rgb.1;
        pkt[16] = rgb.2;
        let s: u32 = pkt[3..].iter().map(|&b| b as u32).sum();
        pkt[1] = (s & 0xFF) as u8;
        pkt[2] = ((s >> 8) & 0xFF) as u8;
        // Envolve com 0x01 (begin) / 0x02 (end): sem o END o firmware fica em
        // modo direto (0x13 do startup) e nao aplica o 0x06 gravado — ao
        // fechar, o modo direto faz timeout e cai no padrao (branco).
        self.query(0x01, 0, 0, &[]);
        let _g = self.lock();
        let _ = self.dev.write(&pkt);
        let _ = self.dev.write(&Self::pkt(0x02, 0, 0, &[]));
    }
}