use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+CookieCollection")]
cordl_type! {
    #[il2cpp("System.Net", "CookieCollection", feature = "System+Net+CookieCollection")]
    class CookieCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_version: i32,
            pub m_list: __il::Gc<crate::System::Collections::ArrayList>,
            pub m_TimeStamp: crate::System::DateTime,
            pub m_has_other_versions: bool,
            pub m_IsReadOnly: bool,
        }
        types {
            #[cfg(feature = "System+Net+CookieCollection+CookieCollectionEnumerator")]
            pub CookieCollectionEnumerator = crate::System::Net::CookieCollection_CookieCollectionEnumerator;
            #[cfg(feature = "System+Net+CookieCollection+Stamp")]
            pub Stamp = crate::System::Net::CookieCollection_Stamp;
        }
        methods {
            inst fn Add_Cookie0(cookie: __il::Gc<crate::System::Net::Cookie>) = "Add";
            inst fn Add_CookieCollection1(cookies: __il::Gc<crate::System::Net::CookieCollection>) = "Add";
            inst fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn IndexOf(cookie: __il::Gc<crate::System::Net::Cookie>) -> i32;
            inst fn InternalAdd(cookie: __il::Gc<crate::System::Net::Cookie>, isStrict: bool) -> i32;
            ctor fn New();
            inst fn RemoveAt(idx: i32);
            inst fn TimeStamp(how: crate::System::Net::CookieCollection_Stamp) -> crate::System::DateTime;
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsOtherVersionSeen() -> bool;
            inst fn get_IsSynchronized() -> bool;
            inst fn get_Item(index: i32) -> __il::Gc<crate::System::Net::Cookie>;
            inst fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+CookieCollection+CookieCollectionEnumerator")]
cordl_type! {
    #[il2cpp("System.Net", "CookieCollection/CookieCollectionEnumerator", feature = "System+Net+CookieCollection+CookieCollectionEnumerator")]
    class CookieCollection_CookieCollectionEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub m_cookies: __il::Gc<crate::System::Net::CookieCollection>,
            pub m_count: i32,
            pub m_index: i32,
            pub m_version: i32,
        }
        methods {
            ctor fn New(cookies: __il::Gc<crate::System::Net::CookieCollection>);
            inst fn System_Collections_IEnumerator_MoveNext() -> bool = "System.Collections.IEnumerator.MoveNext";
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(cookies: __il::Gc<crate::System::Net::CookieCollection>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+CookieCollection+Stamp")]
cordl_type! {
    #[il2cpp("System.Net", "CookieCollection/Stamp")]
    enum CookieCollection_Stamp: i32 {
        Check = 0i32,
        Set = 1i32,
        SetToMaxUsed = 3i32,
        SetToUnused = 2i32,
    }
}
