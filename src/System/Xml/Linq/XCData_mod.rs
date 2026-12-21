use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+XCData")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XCData", feature = "System+Xml+Linq+XCData")]
    class XCData: crate::System::Xml::Linq::XText {
        methods {
            virtual(10) fn CloneNode() -> __il::Gc<crate::System::Xml::Linq::XNode>;
            ctor fn New_Il2CppString0(value: __il::Gc<__il::Il2CppString>);
            ctor fn New_XCData1(other: __il::Gc<crate::System::Xml::Linq::XCData>);
            virtual(8) fn WriteTo(writer: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor_Il2CppString0(value: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_XCData1(other: __il::Gc<crate::System::Xml::Linq::XCData>) = ".ctor";
            virtual(7) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
        }
    }
}
