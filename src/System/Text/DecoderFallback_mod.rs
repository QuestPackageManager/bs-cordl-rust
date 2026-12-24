use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+DecoderFallback")]
cordl_type! {
    #[il2cpp("System.Text", "DecoderFallback", feature = "System+Text+DecoderFallback")]
    class DecoderFallback: __il::Il2CppObject, contract = DecoderFallback_Methods {
        methods {
            abstract(4) fn CreateFallbackBuffer() -> __il::Gc<crate::System::Text::DecoderFallbackBuffer>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_ExceptionFallback() -> __il::Gc<crate::System::Text::DecoderFallback>;
            abstract(5) fn get_MaxCharCount() -> i32;
            static fn get_ReplacementFallback() -> __il::Gc<crate::System::Text::DecoderFallback>;
        }
    }
}
