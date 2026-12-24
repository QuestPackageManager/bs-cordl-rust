use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IEnvironmentLightGroups")]
cordl_type! {
    #[il2cpp("", "IEnvironmentLightGroups", feature = "IEnvironmentLightGroups")]
    interface IEnvironmentLightGroups, contract = IEnvironmentLightGroups_Methods {
        methods {
            virtual(1) fn GetDataForGroup(groupId: i32) -> __il::Gc<crate::GlobalNamespace::ILightGroup>;
            virtual(0) fn get_lightGroups() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::ILightGroup>>>;
        }
    }
}
