use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+ValidatingReaderNodeData")]
cordl_type! {
    #[il2cpp("System.Xml", "ValidatingReaderNodeData", feature = "System+Xml+ValidatingReaderNodeData")]
    class ValidatingReaderNodeData: __il::Il2CppObject {
        fields {
            pub localName: __il::Gc<__il::Il2CppString>,
            pub namespaceUri: __il::Gc<__il::Il2CppString>,
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub nameWPrefix: __il::Gc<__il::Il2CppString>,
            pub rawValue: __il::Gc<__il::Il2CppString>,
            pub originalStringValue: __il::Gc<__il::Il2CppString>,
            pub depth: i32,
            pub attributePSVIInfo: __il::Gc<crate::System::Xml::AttributePSVIInfo>,
            pub nodeType: crate::System::Xml::XmlNodeType,
            pub lineNo: i32,
            pub linePos: i32,
        }
        methods {
            inst fn Clear(nodeType: crate::System::Xml::XmlNodeType);
            inst fn GetAtomizedNameWPrefix(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_0();
            ctor fn New_XmlNodeType1(nodeType: crate::System::Xml::XmlNodeType);
            inst fn SetItemData_Il2CppString1(value: __il::Gc<__il::Il2CppString>) = "SetItemData";
            inst fn SetItemData_Il2CppString2(value: __il::Gc<__il::Il2CppString>, originalStringValue: __il::Gc<__il::Il2CppString>) = "SetItemData";
            inst fn SetItemData_Il2CppString_Il2CppString_i32_0(localName: __il::Gc<__il::Il2CppString>, prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, depth: i32) = "SetItemData";
            inst fn SetLineInfo_IXmlLineInfo1(lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>) = "SetLineInfo";
            inst fn SetLineInfo_i32_i32_0(lineNo: i32, linePos: i32) = "SetLineInfo";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_XmlNodeType1(nodeType: crate::System::Xml::XmlNodeType) = ".ctor";
            inst fn get_AttInfo() -> __il::Gc<crate::System::Xml::AttributePSVIInfo>;
            inst fn get_Depth() -> i32;
            inst fn get_LineNumber() -> i32;
            inst fn get_LinePosition() -> i32;
            inst fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_OriginalStringValue() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            inst fn get_RawValue() -> __il::Gc<__il::Il2CppString>;
            inst fn set_AttInfo(value: __il::Gc<crate::System::Xml::AttributePSVIInfo>);
            inst fn set_Depth(value: i32);
            inst fn set_LocalName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Namespace(value: __il::Gc<__il::Il2CppString>);
            inst fn set_NodeType(value: crate::System::Xml::XmlNodeType);
            inst fn set_Prefix(value: __il::Gc<__il::Il2CppString>);
            inst fn set_RawValue(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
