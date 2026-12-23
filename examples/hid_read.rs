//! Teste: le reports HID de MI_00 e MI_01&COL01 durante 3 s.
use hidapi::HidApi;

fn main() {
    let api = HidApi::new().unwrap();
    let paths: Vec<_> = api
        .device_list()
        .filter(|d| d.vendor_id() == 0x320F && d.product_id() == 0x5016)
        .collect();
    for p in &paths {
        println!("path: {}", p.path().to_string_lossy());
    }
    for tag in ["MI_00", "MI_01&COL01", "COL03", "COL02"] {
        let dev = paths
            .iter()
            .find(|d| p_contains(d.path().to_string_lossy().as_ref(), tag))
            .and_then(|d| api.open_path(d.path()).ok());
        let Some(dev) = dev else {
            println!("{tag}: nao aberto");
            continue;
        };
        let t0 = std::time::Instant::now();
        let mut n_reads = 0;
        let mut n_errs = 0;
        while t0.elapsed().as_secs_f64() < 3.0 {
            let mut buf = [0u8; 64];
            match dev.read_timeout(&mut buf, 50) {
                Ok(n) => {
                    if n > 0 {
                        n_reads += 1;
                        println!("{tag}: read {n} bytes: {:02X?}", &buf[..n.min(16)]);
                    }
                }
                Err(e) => {
                    n_errs += 1;
                    if n_errs <= 2 {
                        println!("{tag}: err {e}");
                    }
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
            }
        }
        println!("{tag}: total reads = {n_reads}, errs = {n_errs}");
    }
}

fn p_contains(s: &str, tag: &str) -> bool {
    s.to_uppercase().contains(tag)
}
