use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+DecoderExceptionFallback")]
cordl_type! {
    #[il2cpp("System.Text", "DecoderExceptionFallback", feature = "System+Text+DecoderExceptionFallback")]
    class DecoderExceptionFallback: crate::System::Text::DecoderFallback {
        methods {
            virtual(4) fn CreateFallbackBuffer() -> __il::Gc<crate::System::Text::DecoderFallbackBuffer>;
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_MaxCharCount() -> i32;
        }
    }
}
