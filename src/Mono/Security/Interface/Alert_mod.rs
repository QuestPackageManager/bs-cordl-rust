use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Interface+Alert")]
cordl_type! {
    #[il2cpp("Mono.Security.Interface", "Alert", feature = "Mono+Security+Interface+Alert")]
    class Alert: __il::Il2CppObject {
        fields {
            pub level: crate::Mono::Security::Interface::AlertLevel,
            pub description: crate::Mono::Security::Interface::AlertDescription,
        }
        methods {
            ctor fn New(description: crate::Mono::Security::Interface::AlertDescription);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(description: crate::Mono::Security::Interface::AlertDescription) = ".ctor";
            inst fn get_Description() -> crate::Mono::Security::Interface::AlertDescription;
            inst fn get_Level() -> crate::Mono::Security::Interface::AlertLevel;
            inst fn inferAlertLevel();
        }
    }
}
