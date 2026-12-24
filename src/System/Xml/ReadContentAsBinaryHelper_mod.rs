use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+ReadContentAsBinaryHelper")]
cordl_type! {
    #[il2cpp("System.Xml", "ReadContentAsBinaryHelper", feature = "System+Xml+ReadContentAsBinaryHelper")]
    class ReadContentAsBinaryHelper: __il::Il2CppObject {
        fields {
            pub reader: __il::Gc<crate::System::Xml::XmlReader>,
            pub state: crate::System::Xml::ReadContentAsBinaryHelper_State,
            pub valueOffset: i32,
            pub isEnd: bool,
            pub canReadValueChunk: bool,
            pub valueChunk: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub valueChunkLength: i32,
            pub decoder: __il::Gc<crate::System::Xml::IncrementalReadDecoder>,
            pub base64Decoder: __il::Gc<crate::System::Xml::Base64Decoder>,
            pub binHexDecoder: __il::Gc<crate::System::Xml::BinHexDecoder>,
        }
        types {
            #[cfg(feature = "System+Xml+ReadContentAsBinaryHelper+State")]
            pub State = crate::System::Xml::ReadContentAsBinaryHelper_State;
        }
        methods {
            static fn CreateOrReset(helper: __il::Gc<crate::System::Xml::ReadContentAsBinaryHelper>, reader: __il::Gc<crate::System::Xml::XmlReader>) -> __il::Gc<crate::System::Xml::ReadContentAsBinaryHelper>;
            inst fn Finish();
            inst fn Init() -> bool;
            inst fn InitBase64Decoder();
            inst fn InitBinHexDecoder();
            inst fn MoveToNextContentNode(moveIfOnContentNode: bool) -> bool;
            ctor fn New(reader: __il::Gc<crate::System::Xml::XmlReader>);
            inst fn ReadContentAsBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            inst fn ReadContentAsBinHex(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            inst fn ReadContentAsBinary(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            inst fn Reset();
            inst fn _ctor(reader: __il::Gc<crate::System::Xml::XmlReader>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+ReadContentAsBinaryHelper+State")]
cordl_type! {
    #[il2cpp("System.Xml", "ReadContentAsBinaryHelper/State")]
    enum ReadContentAsBinaryHelper_State: i32 {
        InReadContent = 1i32,
        InReadElementContent = 2i32,
        None = 0i32,
    }
}
