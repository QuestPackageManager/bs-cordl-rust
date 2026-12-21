use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+PositionInfo")]
cordl_type! {
    #[il2cpp("System.Xml", "PositionInfo", feature = "System+Xml+PositionInfo")]
    class PositionInfo: __il::Il2CppObject {
        implements {
            crate::System::Xml::IXmlLineInfo,
        }
        methods {
            static fn GetPositionInfo(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Xml::PositionInfo>;
            virtual(7) fn HasLineInfo() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_LineNumber() -> i32;
            virtual(9) fn get_LinePosition() -> i32;
        }
    }
}
