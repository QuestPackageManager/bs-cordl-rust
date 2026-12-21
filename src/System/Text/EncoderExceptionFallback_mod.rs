use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+EncoderExceptionFallback")]
cordl_type! {
    #[il2cpp("System.Text", "EncoderExceptionFallback", feature = "System+Text+EncoderExceptionFallback")]
    class EncoderExceptionFallback: crate::System::Text::EncoderFallback {
        methods {
            virtual(4) fn CreateFallbackBuffer() -> __il::Gc<crate::System::Text::EncoderFallbackBuffer>;
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_MaxCharCount() -> i32;
        }
    }
}
