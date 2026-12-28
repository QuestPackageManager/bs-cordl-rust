use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+PInvokeAttributes")]
cordl_type! {
    #[il2cpp("System.Reflection", "PInvokeAttributes")]
    enum PInvokeAttributes: i32 {
        BestFitUseAssem = 0i32,
        NoMangle = 1i32,
        CharSetAnsi = 2i32,
        CharSetUnicode = 4i32,
        CharSetAuto = 6i32,
        BestFitEnabled = 16i32,
        BestFitDisabled = 32i32,
        BestFitMask = 48i32,
        SupportsLastError = 64i32,
        CallConvWinapi = 256i32,
        CallConvCdecl = 512i32,
        CallConvStdcall = 768i32,
        CallConvThiscall = 1024i32,
        CallConvFastcall = 1280i32,
        CallConvMask = 1792i32,
        ThrowOnUnmappableCharEnabled = 4096i32,
        ThrowOnUnmappableCharDisabled = 8192i32,
        ThrowOnUnmappableCharMask = 12288i32,
        MaxValue = 65535i32,
        ;
        CharSetNotSpec = BestFitUseAssem,
        ThrowOnUnmappableCharUseAssem = BestFitUseAssem,
        CharSetMask = CharSetAuto,
    }
}
