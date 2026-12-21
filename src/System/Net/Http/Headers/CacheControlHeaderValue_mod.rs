use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+CacheControlHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "CacheControlHeaderValue", feature = "System+Net+Http+Headers+CacheControlHeaderValue")]
    class CacheControlHeaderValue: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub extensions: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::Headers::NameValueHeaderValue>>>,
            pub no_cache_headers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub private_headers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub _MaxAge_k__BackingField: crate::System::Nullable_1<crate::System::TimeSpan>,
            pub _MaxStale_k__BackingField: bool,
            pub _MaxStaleLimit_k__BackingField: crate::System::Nullable_1<crate::System::TimeSpan>,
            pub _MinFresh_k__BackingField: crate::System::Nullable_1<crate::System::TimeSpan>,
            pub _MustRevalidate_k__BackingField: bool,
            pub _NoCache_k__BackingField: bool,
            pub _NoStore_k__BackingField: bool,
            pub _NoTransform_k__BackingField: bool,
            pub _OnlyIfCached_k__BackingField: bool,
            pub _Private_k__BackingField: bool,
            pub _ProxyRevalidate_k__BackingField: bool,
            pub _Public_k__BackingField: bool,
            pub _SharedMaxAge_k__BackingField: crate::System::Nullable_1<crate::System::TimeSpan>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::CacheControlHeaderValue>>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_Extensions() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::System::Net::Http::Headers::NameValueHeaderValue>>>;
            inst fn get_MaxAge() -> crate::System::Nullable_1<crate::System::TimeSpan>;
            inst fn get_MaxStale() -> bool;
            inst fn get_MaxStaleLimit() -> crate::System::Nullable_1<crate::System::TimeSpan>;
            inst fn get_MinFresh() -> crate::System::Nullable_1<crate::System::TimeSpan>;
            inst fn get_MustRevalidate() -> bool;
            inst fn get_NoCache() -> bool;
            inst fn get_NoCacheHeaders() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_NoStore() -> bool;
            inst fn get_NoTransform() -> bool;
            inst fn get_OnlyIfCached() -> bool;
            inst fn get_Private() -> bool;
            inst fn get_PrivateHeaders() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_ProxyRevalidate() -> bool;
            inst fn get_Public() -> bool;
            inst fn get_SharedMaxAge() -> crate::System::Nullable_1<crate::System::TimeSpan>;
            inst fn set_MaxAge(value: crate::System::Nullable_1<crate::System::TimeSpan>);
            inst fn set_MaxStale(value: bool);
            inst fn set_MaxStaleLimit(value: crate::System::Nullable_1<crate::System::TimeSpan>);
            inst fn set_MinFresh(value: crate::System::Nullable_1<crate::System::TimeSpan>);
            inst fn set_MustRevalidate(value: bool);
            inst fn set_NoCache(value: bool);
            inst fn set_NoStore(value: bool);
            inst fn set_NoTransform(value: bool);
            inst fn set_OnlyIfCached(value: bool);
            inst fn set_Private(value: bool);
            inst fn set_ProxyRevalidate(value: bool);
            inst fn set_Public(value: bool);
            inst fn set_SharedMaxAge(value: crate::System::Nullable_1<crate::System::TimeSpan>);
        }
    }
}
