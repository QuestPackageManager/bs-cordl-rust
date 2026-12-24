use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+IDtdParserAdapter")]
cordl_type! {
    #[il2cpp("System.Xml", "IDtdParserAdapter", feature = "System+Xml+IDtdParserAdapter")]
    interface IDtdParserAdapter, contract = IDtdParserAdapter_Methods {
        methods {
            virtual(13) fn OnNewLine(pos: i32);
            virtual(23) fn OnPublicId(publicId: __il::Gc<__il::Il2CppString>, keywordLineInfo: crate::System::Xml::LineInfo, publicLiteralLineInfo: crate::System::Xml::LineInfo);
            virtual(22) fn OnSystemId(systemId: __il::Gc<__il::Il2CppString>, keywordLineInfo: crate::System::Xml::LineInfo, systemLiteralLineInfo: crate::System::Xml::LineInfo);
            virtual(17) fn ParseComment(sb: __il::Gc<crate::System::Text::StringBuilder>);
            virtual(15) fn ParseNamedCharRef(expand: bool, internalSubsetBuilder: __il::Gc<crate::System::Text::StringBuilder>) -> i32;
            virtual(14) fn ParseNumericCharRef(internalSubsetBuilder: __il::Gc<crate::System::Text::StringBuilder>) -> i32;
            virtual(16) fn ParsePI(sb: __il::Gc<crate::System::Text::StringBuilder>);
            virtual(19) fn PopEntity(oldEntity: __il::ByRefMut<__il::Gc<crate::System::Xml::IDtdEntityInfo>>, newEntityId: __il::ByRefMut<i32>) -> bool;
            virtual(18) fn PushEntity(entity: __il::Gc<crate::System::Xml::IDtdEntityInfo>, entityId: __il::ByRefMut<i32>) -> bool;
            virtual(20) fn PushExternalSubset(systemId: __il::Gc<__il::Il2CppString>, publicId: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(21) fn PushInternalDtd(baseUri: __il::Gc<__il::Il2CppString>, internalDtd: __il::Gc<__il::Il2CppString>);
            virtual(12) fn ReadData() -> i32;
            virtual(24) fn Throw(e: __il::Gc<crate::System::Exception>);
            virtual(2) fn get_BaseUri() -> __il::Gc<crate::System::Uri>;
            virtual(5) fn get_CurrentPosition() -> i32;
            virtual(10) fn get_EntityStackLength() -> i32;
            virtual(11) fn get_IsEntityEolNormalized() -> bool;
            virtual(9) fn get_IsEof() -> bool;
            virtual(7) fn get_LineNo() -> i32;
            virtual(8) fn get_LineStartPosition() -> i32;
            virtual(0) fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            virtual(1) fn get_NamespaceResolver() -> __il::Gc<crate::System::Xml::IXmlNamespaceResolver>;
            virtual(3) fn get_ParsingBuffer() -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            virtual(4) fn get_ParsingBufferLength() -> i32;
            virtual(6) fn set_CurrentPosition(value: i32);
        }
    }
}
