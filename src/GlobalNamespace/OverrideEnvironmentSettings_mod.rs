use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OverrideEnvironmentSettings")]
cordl_type! {
    #[il2cpp("", "OverrideEnvironmentSettings", feature = "OverrideEnvironmentSettings")]
    class OverrideEnvironmentSettings: __il::Il2CppObject {
        fields {
            pub _overrideEnvironments: bool,
            pub _data: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::EnvironmentType, __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>>>,
        }
        methods {
            inst fn GetOverrideEnvironmentInfoForType(environmentType: crate::GlobalNamespace::EnvironmentType) -> __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>;
            ctor fn New();
            inst fn SetEnvironmentInfoForType(environmentType: crate::GlobalNamespace::EnvironmentType, environmentInfo: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>);
            inst fn _ctor() = ".ctor";
            inst fn get_overrideEnvironments() -> bool;
            inst fn set_overrideEnvironments(value: bool);
        }
    }
}
