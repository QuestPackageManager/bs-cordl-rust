use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+UTF8Encoding+UTF8EncodingSealed")]
cordl_type! {
    #[il2cpp("System.Text", "UTF8Encoding/UTF8EncodingSealed", feature = "System+Text+UTF8Encoding+UTF8EncodingSealed")]
    class UTF8Encoding_UTF8EncodingSealed: crate::System::Text::UTF8Encoding {
        methods {
            ctor fn New(encoderShouldEmitUTF8Identifier: bool);
            inst fn _ctor(encoderShouldEmitUTF8Identifier: bool) = ".ctor";
            virtual(7) fn get_Preamble() -> crate::System::ReadOnlySpan_1<u8>;
        }
    }
}
