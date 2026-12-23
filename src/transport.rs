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

    /// Keymap de fabrica (378 bytes) capturado do OEM ao fechar — o comando
    /// 0x09 grava este keymap, NAO o frame RGB. Enviar o frame RGB aqui
    /// corrompe o estado gravado e o firmware cai no padrao ao pressionar
    /// uma tecla.
    const KEYMAP: [u8; 378] = [
        32, 0, 41, 32, 0, 53, 32, 0, 43, 32, 0, 57, 32, 2,
        0, 32, 1, 0, 32, 0, 58, 32, 0, 30, 32, 0, 20, 32,
        0, 4, 32, 0, 100, 32, 8, 0, 32, 0, 59, 32, 0, 31,
        32, 0, 26, 32, 0, 22, 32, 0, 29, 32, 4, 0, 32, 0,
        60, 32, 0, 32, 32, 0, 8, 32, 0, 7, 32, 0, 27, 32,
        0, 44, 32, 0, 61, 32, 0, 33, 32, 0, 21, 32, 0, 9,
        32, 0, 6, 0, 0, 0, 32, 0, 62, 32, 0, 34, 32, 0,
        23, 32, 0, 10, 32, 0, 25, 160, 1, 0, 32, 0, 63, 32,
        0, 35, 32, 0, 28, 32, 0, 11, 32, 0, 5, 32, 0, 101,
        32, 0, 64, 32, 0, 36, 32, 0, 24, 32, 0, 13, 32, 0,
        17, 0, 0, 0, 32, 0, 65, 32, 0, 37, 32, 0, 12, 32,
        0, 14, 32, 0, 16, 32, 16, 0, 32, 0, 66, 32, 0, 38,
        32, 0, 18, 32, 0, 15, 32, 0, 54, 0, 0, 0, 32, 0,
        67, 32, 0, 39, 32, 0, 19, 32, 0, 51, 32, 0, 55, 0,
        0, 0, 32, 0, 68, 32, 0, 45, 32, 0, 47, 32, 0, 52,
        32, 0, 56, 32, 64, 0, 32, 0, 69, 32, 0, 46, 32, 0,
        48, 32, 0, 50, 32, 0, 135, 0, 0, 0, 0, 0, 0, 32,
        0, 42, 0, 0, 0, 32, 0, 40, 32, 32, 0, 0, 0, 0,
        32, 0, 70, 32, 0, 73, 32, 0, 76, 0, 0, 0, 0, 0,
        0, 32, 0, 80, 32, 0, 71, 32, 0, 74, 32, 0, 77, 0,
        0, 0, 32, 0, 82, 32, 0, 81, 32, 0, 72, 32, 0, 75,
        32, 0, 78, 0, 0, 0, 0, 0, 0, 32, 0, 79, 48, 205,
        0, 32, 0, 83, 32, 0, 95, 32, 0, 92, 32, 0, 89, 0,
        0, 0, 48, 182, 0, 32, 0, 84, 32, 0, 96, 32, 0, 93,
        32, 0, 90, 32, 0, 98, 48, 181, 0, 32, 0, 85, 32, 0,
        97, 32, 0, 94, 32, 0, 91, 32, 0, 99, 0, 0, 0, 32,
        0, 86, 32, 0, 87, 32, 0, 133, 32, 0, 88, 0, 0, 0
    ];

    /// Grava o estado no firmware ao fechar: 5x0x06 (cores, como o "Aplicar"
    /// do OEM — mesma cor em todas as regioes) + 7 chunks de 0x09 com o
    /// keymap de fabrica. Sem 0x01/0x02/0x13.
    pub fn save_colors(&self, rgb: (u8, u8, u8)) {
        let mut cfg = [0u8; 56];
        cfg[0] = 85;
        cfg[2] = 1;
        cfg[3] = 3;
        cfg[4] = 4;
        cfg[7] = rgb.0;
        cfg[8] = rgb.1;
        cfg[9] = rgb.2;
        for _ in 0..5 {
            self.write_raw(0x06, 56, 0, &cfg);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let mut off = 0usize;
        while off < Self::KEYMAP.len() {
            let end = (off + 56).min(Self::KEYMAP.len());
            self.write_raw(0x09, (end - off) as u8, off as u16, &Self::KEYMAP[off..end]);
            off = end;
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
}