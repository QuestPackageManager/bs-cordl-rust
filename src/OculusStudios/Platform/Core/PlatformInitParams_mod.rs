use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+PlatformInitParams")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "PlatformInitParams", feature = "OculusStudios+Platform+Core+PlatformInitParams")]
    class PlatformInitParams: __il::Il2CppObject {
        fields {
            pub appId: u64,
            pub logger: __il::Gc<crate::OculusStudios::Platform::Core::IPlatformLogger>,
            pub destinationDefinitions: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::OculusStudios::Platform::Core::IRichPresenceDefinition>>>,
            pub productDefinitions: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::OculusStudios::Platform::Core::IProductDefinition>>>,
            pub achievementIdDefinitions: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
            pub graphApiUrl: __il::Gc<__il::Il2CppString>,
            pub graphAppId: crate::System::Nullable_1<u64>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
