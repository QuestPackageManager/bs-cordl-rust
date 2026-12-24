use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILightGroup")]
cordl_type! {
    #[il2cpp("", "ILightGroup", feature = "ILightGroup")]
    interface ILightGroup, contract = ILightGroup_Methods {
        methods {
            virtual(3) fn get_countProvider() -> __il::Gc<crate::GlobalNamespace::LightGroupCountProvider>;
            virtual(0) fn get_groupId() -> i32;
            virtual(2) fn get_groupName() -> __il::Gc<__il::Il2CppString>;
            virtual(1) fn get_numberOfElements() -> i32;
        }
    }
}
