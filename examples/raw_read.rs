use hidapi::HidApi;
use winapi::um::fileapi::ReadFile;
use winapi::um::handleapi::INVALID_HANDLE_VALUE;

fn main() {
    let api = HidApi::new().unwrap();
    let dev = api
        .device_list()
        .filter(|d| d.vendor_id() == 0x320F && d.product_id() == 0x5016)
        .find(|d| d.path().to_string_lossy().to_uppercase().contains("MI_00"))
        .and_then(|d| api.open_path(d.path()).ok())
        .unwrap();
    let h = dev.as_raw();
    println!("handle = {h:?} (invalid = {:?})", h == INVALID_HANDLE_VALUE);
    let mut buf = [0u8; 64];
    let mut done = 0u32;
    let r = unsafe { ReadFile(h as *mut _, buf.as_mut_ptr() as *mut _, 64, &mut done, std::ptr::null_mut()) };
    println!("ReadFile = {r}, done = {done}, bytes = {:02X?}", &buf[..done as usize]);
    let e = unsafe { winapi::um::errhandlingapi::GetLastError() };
    println!("GetLastError = {e:#x}");
}
