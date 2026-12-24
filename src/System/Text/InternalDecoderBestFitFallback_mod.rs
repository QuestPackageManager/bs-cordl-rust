use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+InternalDecoderBestFitFallback")]
cordl_type! {
    #[il2cpp("System.Text", "InternalDecoderBestFitFallback", feature = "System+Text+InternalDecoderBestFitFallback")]
    class InternalDecoderBestFitFallback: crate::System::Text::DecoderFallback {
        fields {
            pub _encoding: __il::Gc<crate::System::Text::Encoding>,
            pub _arrayBestFit: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub _cReplacement: __il::Il2CppChar,
        }
        methods {
            virtual(4) fn CreateFallbackBuffer() -> __il::Gc<crate::System::Text::DecoderFallbackBuffer>;
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(encoding: __il::Gc<crate::System::Text::Encoding>);
            inst fn _ctor(encoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
            virtual(5) fn get_MaxCharCount() -> i32;
        }
    }
}
