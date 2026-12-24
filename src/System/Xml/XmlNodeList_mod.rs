use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlNodeList")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlNodeList", feature = "System+Xml+XmlNodeList")]
    class XmlNodeList: __il::Il2CppObject, contract = XmlNodeList_Methods {
        implements {
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
        }
        methods {
            abstract(8) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            abstract(6) fn Item(index: i32) -> __il::Gc<crate::System::Xml::XmlNode>;
            ctor fn New();
            virtual(10) fn PrivateDisposeNodeList();
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn _ctor() = ".ctor";
            abstract(7) fn get_Count() -> i32;
            virtual(9) fn get_ItemOf(i: i32) -> __il::Gc<crate::System::Xml::XmlNode>;
        }
    }
}
