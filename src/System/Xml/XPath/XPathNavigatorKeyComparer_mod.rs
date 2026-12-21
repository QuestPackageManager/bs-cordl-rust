use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XPath+XPathNavigatorKeyComparer")]
cordl_type! {
    #[il2cpp("System.Xml.XPath", "XPathNavigatorKeyComparer", feature = "System+Xml+XPath+XPathNavigatorKeyComparer")]
    class XPathNavigatorKeyComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEqualityComparer,
        }
        methods {
            ctor fn New();
            inst fn System_Collections_IEqualityComparer_Equals(obj1: __il::Gc<__il::Il2CppObject>, obj2: __il::Gc<__il::Il2CppObject>) -> bool = "System.Collections.IEqualityComparer.Equals";
            inst fn System_Collections_IEqualityComparer_GetHashCode(obj: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IEqualityComparer.GetHashCode";
            inst fn _ctor() = ".ctor";
        }
    }
}
