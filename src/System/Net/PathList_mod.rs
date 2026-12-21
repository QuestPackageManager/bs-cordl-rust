use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+PathList")]
cordl_type! {
    #[il2cpp("System.Net", "PathList", feature = "System+Net+PathList")]
    class PathList: __il::Il2CppObject {
        fields {
            pub m_list: __il::Gc<crate::System::Collections::SortedList>,
        }
        types {
            #[cfg(feature = "System+Net+PathList+PathListComparer")]
            pub PathListComparer = crate::System::Net::PathList_PathListComparer;
        }
        methods {
            inst fn GetCookiesCount() -> i32;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::ICollection>;
            inst fn set_Item(s: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+PathList+PathListComparer")]
cordl_type! {
    #[il2cpp("System.Net", "PathList/PathListComparer", feature = "System+Net+PathList+PathListComparer")]
    class PathList_PathListComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::IComparer,
        }
        methods {
            ctor fn New();
            inst fn System_Collections_IComparer_Compare(ol: __il::Gc<__il::Il2CppObject>, _cordl_or: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IComparer.Compare";
            inst fn _ctor() = ".ctor";
        }
    }
}
