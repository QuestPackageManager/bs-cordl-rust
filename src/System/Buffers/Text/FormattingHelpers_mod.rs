use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Buffers+Text+FormattingHelpers")]
cordl_type! {
    #[il2cpp("System.Buffers.Text", "FormattingHelpers", feature = "System+Buffers+Text+FormattingHelpers")]
    class FormattingHelpers: __il::Il2CppObject {
        methods {
            static fn CountDigits_u32_1(value: u32) -> i32 = "CountDigits";
            static fn CountDigits_u64_0(value: u64) -> i32 = "CountDigits";
            static fn CountHexDigits(value: u64) -> i32;
        }
    }
}
