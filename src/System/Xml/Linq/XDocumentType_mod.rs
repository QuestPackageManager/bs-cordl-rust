use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+XDocumentType")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XDocumentType", feature = "System+Xml+Linq+XDocumentType")]
    class XDocumentType: crate::System::Xml::Linq::XNode {
        fields {
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _publicId: __il::Gc<__il::Il2CppString>,
            pub _systemId: __il::Gc<__il::Il2CppString>,
            pub _internalSubset: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(10) fn CloneNode() -> __il::Gc<crate::System::Xml::Linq::XNode>;
            ctor fn New_Il2CppString_Il2CppString_Il2CppString_Il2CppString0(name: __il::Gc<__il::Il2CppString>, publicId: __il::Gc<__il::Il2CppString>, systemId: __il::Gc<__il::Il2CppString>, internalSubset: __il::Gc<__il::Il2CppString>);
            ctor fn New_XDocumentType1(other: __il::Gc<crate::System::Xml::Linq::XDocumentType>);
            virtual(8) fn WriteTo(writer: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor_Il2CppString_Il2CppString_Il2CppString_Il2CppString0(name: __il::Gc<__il::Il2CppString>, publicId: __il::Gc<__il::Il2CppString>, systemId: __il::Gc<__il::Il2CppString>, internalSubset: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_XDocumentType1(other: __il::Gc<crate::System::Xml::Linq::XDocumentType>) = ".ctor";
            inst fn get_InternalSubset() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_PublicId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SystemId() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
