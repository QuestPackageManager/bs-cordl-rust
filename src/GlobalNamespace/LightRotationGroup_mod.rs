use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightRotationGroup")]
cordl_type! {
    #[il2cpp("", "LightRotationGroup", feature = "LightRotationGroup")]
    class LightRotationGroup: crate::GlobalNamespace::LightTransformGroup_3<__il::Gc<crate::GlobalNamespace::LightGroupRotationXTransform>, __il::Gc<crate::GlobalNamespace::LightGroupRotationYTransform>, __il::Gc<crate::GlobalNamespace::LightGroupRotationZTransform>>, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(16) fn get_transformGroupType() -> crate::GlobalNamespace::LightTransformGroupType;
        }
    }
}
