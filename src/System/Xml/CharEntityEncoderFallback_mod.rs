use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+CharEntityEncoderFallback")]
cordl_type! {
    #[il2cpp("System.Xml", "CharEntityEncoderFallback", feature = "System+Xml+CharEntityEncoderFallback")]
    class CharEntityEncoderFallback: crate::System::Text::EncoderFallback {
        fields {
            pub fallbackBuffer: __il::Gc<crate::System::Xml::CharEntityEncoderFallbackBuffer>,
            pub textContentMarks: __il::Gc<__il::Il2CppArray<i32>>,
            pub endMarkPos: i32,
            pub curMarkPos: i32,
            pub startOffset: i32,
        }
        methods {
            inst fn CanReplaceAt(index: i32) -> bool;
            virtual(4) fn CreateFallbackBuffer() -> __il::Gc<crate::System::Text::EncoderFallbackBuffer>;
            ctor fn New();
            inst fn Reset(textContentMarks: __il::Gc<__il::Il2CppArray<i32>>, endMarkPos: i32);
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_MaxCharCount() -> i32;
            inst fn set_StartOffset(value: i32);
        }
    }
}
