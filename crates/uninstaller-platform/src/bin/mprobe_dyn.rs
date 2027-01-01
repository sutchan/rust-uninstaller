// 动态加载探测：绕过 raw-dylib 导入库，直接用 LoadLibrary/GetProcAddress 调用 MSI API
use windows::core::w;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::Foundation::{FreeLibrary, HMODULE};

type EnumFn = unsafe extern "system" fn(u32, *mut u16) -> u32;
type GetFn = unsafe extern "system" fn(*const u16, *const u16, *mut u16, *mut u32) -> u32;

fn main() {
    unsafe {
        let h: HMODULE = LoadLibraryW(w!("msi.dll")).unwrap();
        let enum_ptr = GetProcAddress(h, windows::core::s!("MsiEnumProductsW")).unwrap();
        let get_ptr = GetProcAddress(h, windows::core::s!("MsiGetProductInfoW")).unwrap();
        let enum_f: EnumFn = std::mem::transmute(enum_ptr);
        let get_f: GetFn = std::mem::transmute(get_ptr);

        let mut index = 0u32;
        let mut count = 0u32;
        loop {
            let mut guid = [0u16; 40];
            let st = enum_f(index, guid.as_mut_ptr());
            if st != 0 {
                break;
            }
            let end = guid.iter().position(|&c| c == 0).unwrap_or(guid.len());
            let mut code: Vec<u16> = guid[..end].to_vec();
            code.push(0);
            for prop in ["ProductName", "Publisher", "ProductVersion", "InstallLocation"] {
                let mut p: Vec<u16> = prop.encode_utf16().collect();
                p.push(0);
                let mut needed = 0u32;
                let probe = get_f(code.as_ptr(), p.as_ptr(), std::ptr::null_mut(), &mut needed);
                if probe != 234 {
                    continue;
                }
                let mut buf = vec![0u16; needed as usize + 1];
                let mut len = needed + 1;
                let st = get_f(code.as_ptr(), p.as_ptr(), buf.as_mut_ptr(), &mut len);
                let _ = st;
            }
            index += 1;
            count += 1;
        }
        println!("dyn records={count}");
        let _ = FreeLibrary(h);
    }
}
