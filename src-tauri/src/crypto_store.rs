use base64::Engine;

const DPAPI_PREFIX: &str = "dpapi:v1:";

#[cfg(target_os = "windows")]
mod win_dpapi {
    use std::ffi::c_void;
    use std::ptr;

    #[repr(C)]
    struct DataBlob {
        cb_data: u32,
        pb_data: *mut u8,
    }

    #[link(name = "crypt32")]
    extern "system" {
        fn CryptProtectData(
            p_data_in: *const DataBlob,
            sz_data_descr: *const u16,
            p_optional_entropy: *const DataBlob,
            pv_reserved: *mut c_void,
            p_prompt_struct: *mut c_void,
            dw_flags: u32,
            p_data_out: *mut DataBlob,
        ) -> i32;

        fn CryptUnprotectData(
            p_data_in: *const DataBlob,
            ppsz_data_descr: *mut *mut u16,
            p_optional_entropy: *const DataBlob,
            pv_reserved: *mut c_void,
            p_prompt_struct: *mut c_void,
            dw_flags: u32,
            p_data_out: *mut DataBlob,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(h_mem: *mut c_void) -> *mut c_void;
    }

    const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x1;

    pub fn protect(plain: &[u8]) -> Option<Vec<u8>> {
        if plain.is_empty() {
            return Some(Vec::new());
        }
        let mut input = plain.to_vec();
        let in_blob = DataBlob {
            cb_data: input.len() as u32,
            pb_data: input.as_mut_ptr(),
        };
        let mut out_blob = DataBlob {
            cb_data: 0,
            pb_data: ptr::null_mut(),
        };

        let ok = unsafe {
            CryptProtectData(
                &in_blob,
                ptr::null(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out_blob,
            )
        };
        if ok == 0 || out_blob.pb_data.is_null() {
            return None;
        }
        let result = unsafe {
            let slice = std::slice::from_raw_parts(out_blob.pb_data, out_blob.cb_data as usize);
            let vec = slice.to_vec();
            LocalFree(out_blob.pb_data as *mut c_void);
            vec
        };
        Some(result)
    }

    pub fn unprotect(cipher: &[u8]) -> Option<Vec<u8>> {
        if cipher.is_empty() {
            return Some(Vec::new());
        }
        let mut input = cipher.to_vec();
        let in_blob = DataBlob {
            cb_data: input.len() as u32,
            pb_data: input.as_mut_ptr(),
        };
        let mut out_blob = DataBlob {
            cb_data: 0,
            pb_data: ptr::null_mut(),
        };

        let ok = unsafe {
            CryptUnprotectData(
                &in_blob,
                ptr::null_mut(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out_blob,
            )
        };
        if ok == 0 || out_blob.pb_data.is_null() {
            return None;
        }
        let result = unsafe {
            let slice = std::slice::from_raw_parts(out_blob.pb_data, out_blob.cb_data as usize);
            let vec = slice.to_vec();
            LocalFree(out_blob.pb_data as *mut c_void);
            vec
        };
        Some(result)
    }
}

/// Criptografa uma string sensível para armazenamento em disco usando DPAPI do usuário Windows.
pub fn encrypt_secret(plain: &str) -> String {
    if plain.is_empty() || plain.starts_with(DPAPI_PREFIX) {
        return plain.to_string();
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(cipher) = win_dpapi::protect(plain.as_bytes()) {
            let b64 = base64::engine::general_purpose::STANDARD.encode(cipher);
            return format!("{}{}", DPAPI_PREFIX, b64);
        }
    }
    plain.to_string()
}

/// Descriptografa uma string protegida com DPAPI; aceita texto legado sem prefixo transparentemente.
pub fn decrypt_secret(stored: &str) -> String {
    let Some(b64) = stored.strip_prefix(DPAPI_PREFIX) else {
        return stored.to_string();
    };
    #[cfg(target_os = "windows")]
    {
        if let Ok(cipher) = base64::engine::general_purpose::STANDARD.decode(b64.as_bytes()) {
            if let Some(plain) = win_dpapi::unprotect(&cipher) {
                if let Ok(s) = String::from_utf8(plain) {
                    return s;
                }
            }
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dpapi_roundtrip() {
        let original = "chave-secreta-pulse-2026!";
        let enc = encrypt_secret(original);
        #[cfg(target_os = "windows")]
        {
            assert!(enc.starts_with(DPAPI_PREFIX));
            assert_ne!(enc, original);
        }
        let dec = decrypt_secret(&enc);
        assert_eq!(dec, original);
    }
}
