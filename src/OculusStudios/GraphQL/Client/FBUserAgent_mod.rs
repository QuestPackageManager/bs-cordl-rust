use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+FBUserAgent")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "FBUserAgent", feature = "OculusStudios+GraphQL+Client+FBUserAgent")]
    class FBUserAgent: crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>> {
        fields {
            pub friendlyNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub sb_: __il::Gc<crate::System::Text::StringBuilder>,
        }
        consts {
            APP_NAME: &'static str = "FBAN";
            APP_VERSION: &'static str = "FBAV";
            BUILD_VERSION: &'static str = "FBBV";
            DEVICE: &'static str = "FBDV";
            LOCALE: &'static str = "FBLC";
            SYSTEM_NAME: &'static str = "FBSN";
            SYSTEM_VERSION: &'static str = "FBSV";
        }
        methods {
            inst fn AddEncodedProperties();
            inst fn AddFriendlyNames();
            static fn EncodedPropertyKeys() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            inst fn GetPropertyOrNull(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn Serialize() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_appName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_appVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn get_buildVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn get_device() -> __il::Gc<__il::Il2CppString>;
            inst fn get_locale() -> __il::Gc<__il::Il2CppString>;
            inst fn get_systemName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_systemVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn set_appName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_appVersion(value: __il::Gc<__il::Il2CppString>);
            inst fn set_buildVersion(value: __il::Gc<__il::Il2CppString>);
            inst fn set_device(value: __il::Gc<__il::Il2CppString>);
            inst fn set_locale(value: __il::Gc<__il::Il2CppString>);
            inst fn set_systemName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_systemVersion(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
