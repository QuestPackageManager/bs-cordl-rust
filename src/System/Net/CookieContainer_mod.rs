use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+CookieContainer")]
cordl_type! {
    #[il2cpp("System.Net", "CookieContainer", feature = "System+Net+CookieContainer")]
    class CookieContainer: __il::Il2CppObject {
        fields {
            pub m_domainTable: __il::Gc<crate::System::Collections::Hashtable>,
            pub m_maxCookieSize: i32,
            pub m_maxCookies: i32,
            pub m_maxCookiesPerDomain: i32,
            pub m_count: i32,
            pub m_fqdnMyDomain: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Add(cookie: __il::Gc<crate::System::Net::Cookie>, throwOnError: bool);
            inst fn AddRemoveDomain(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::System::Net::PathList>);
            inst fn AgeCookies(domain: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn BuildCookieCollectionFromDomainMatches(uri: __il::Gc<crate::System::Uri>, isSecure: bool, port: i32, cookies: __il::Gc<crate::System::Net::CookieCollection>, domainAttribute: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>, matchOnlyPlainCookie: bool);
            inst fn CookieCutter(uri: __il::Gc<crate::System::Uri>, headerName: __il::Gc<__il::Il2CppString>, setCookieHeader: __il::Gc<__il::Il2CppString>, isThrow: bool) -> __il::Gc<crate::System::Net::CookieCollection>;
            inst fn ExpireCollection(cc: __il::Gc<crate::System::Net::CookieCollection>) -> i32;
            inst fn GetCookieHeader_ByRefMut1(uri: __il::Gc<crate::System::Uri>, optCookie2: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> __il::Gc<__il::Il2CppString> = "GetCookieHeader";
            inst fn GetCookieHeader_Uri0(uri: __il::Gc<crate::System::Uri>) -> __il::Gc<__il::Il2CppString> = "GetCookieHeader";
            inst fn InternalGetCookies(uri: __il::Gc<crate::System::Uri>) -> __il::Gc<crate::System::Net::CookieCollection>;
            inst fn IsLocalDomain(host: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn MergeUpdateCollections(destination: __il::Gc<crate::System::Net::CookieCollection>, source: __il::Gc<crate::System::Net::CookieCollection>, port: i32, isSecure: bool, isPlainOnly: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
