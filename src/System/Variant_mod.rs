use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Variant")]
cordl_type! {
    #[il2cpp("System", "Variant", feature = "System+Variant")]
    struct Variant, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<24, u64>,
        }
        accessors {
            safe fn vt, set_vt: i16 = 0x0;
            safe fn wReserved1, set_wReserved1: u16 = 0x2;
            safe fn wReserved2, set_wReserved2: u16 = 0x4;
            safe fn wReserved3, set_wReserved3: u16 = 0x6;
            safe fn llVal, set_llVal: i64 = 0x8;
            safe fn lVal, set_lVal: i32 = 0x8;
            safe fn bVal, set_bVal: u8 = 0x8;
            safe fn iVal, set_iVal: i16 = 0x8;
            safe fn fltVal, set_fltVal: f32 = 0x8;
            safe fn dblVal, set_dblVal: f64 = 0x8;
            safe fn boolVal, set_boolVal: i16 = 0x8;
            unsafe fn bstrVal, set_bstrVal: crate::System::IntPtr = 0x8;
            safe fn cVal, set_cVal: i8 = 0x8;
            safe fn uiVal, set_uiVal: u16 = 0x8;
            safe fn ulVal, set_ulVal: u32 = 0x8;
            safe fn ullVal, set_ullVal: u64 = 0x8;
            safe fn intVal, set_intVal: i32 = 0x8;
            safe fn uintVal, set_uintVal: u32 = 0x8;
            unsafe fn pdispVal, set_pdispVal: crate::System::IntPtr = 0x8;
            unsafe fn bRecord, set_bRecord: crate::System::BRECORD = 0x8;
        }
        methods {
            inst fn Clear();
        }
    }
}
