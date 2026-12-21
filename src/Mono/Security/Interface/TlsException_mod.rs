use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Interface+TlsException")]
cordl_type! {
    #[il2cpp("Mono.Security.Interface", "TlsException", feature = "Mono+Security+Interface+TlsException")]
    class TlsException: crate::System::Exception {
        fields {
            pub alert: __il::Gc<crate::Mono::Security::Interface::Alert>,
        }
        methods {
            ctor fn New_Alert0(alert: __il::Gc<crate::Mono::Security::Interface::Alert>, message: __il::Gc<__il::Il2CppString>);
            ctor fn New_AlertDescription1(description: crate::Mono::Security::Interface::AlertDescription, message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Alert0(alert: __il::Gc<crate::Mono::Security::Interface::Alert>, message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_AlertDescription1(description: crate::Mono::Security::Interface::AlertDescription, message: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
