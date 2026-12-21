use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentLightGroups")]
cordl_type! {
    #[il2cpp("", "EnvironmentLightGroups", feature = "EnvironmentLightGroups")]
    class EnvironmentLightGroups: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IEnvironmentLightGroups,
        }
        fields {
            pub _lightGroupSOList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LightGroupSO>>>,
            pub _lightGroupSODict: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::GlobalNamespace::LightGroupSO>>>,
            pub _lightGroupSOListForLightGroupDataDict: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LightGroupSO>>>,
        }
        methods {
            inst fn GetDataForGroup(groupId: i32) -> __il::Gc<crate::GlobalNamespace::ILightGroup>;
            ctor fn New(lightGroups: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LightGroupSO>>>);
            inst fn Sort();
            inst fn _ctor(lightGroups: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LightGroupSO>>>) = ".ctor";
            inst fn get_lightGroupSOList() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LightGroupSO>>>;
            inst fn get_lightGroups() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::ILightGroup>>>;
        }
    }
}
