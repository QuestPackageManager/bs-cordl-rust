use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightTransformGroup_3")]
cordl_type! {
    #[il2cpp("", "LightTransformGroup`3", feature = "LightTransformGroup_3")]
    class LightTransformGroup_3<TX, TY, TZ>: crate::GlobalNamespace::LightGroupSubsystem, contract = LightTransformGroup_3_Methods, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ILightGroup,
            crate::GlobalNamespace::ILightTransformGroup,
        }
        fields {
            pub _mirrorX: bool,
            pub _mirrorY: bool,
            pub _mirrorZ: bool,
            pub _xTransforms: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _yTransforms: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _zTransforms: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Transform>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_count() -> i32;
            inst fn get_countProvider() -> __il::Gc<crate::GlobalNamespace::LightGroupCountProvider>;
            inst fn get_groupName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_mirrorX() -> bool;
            inst fn get_mirrorY() -> bool;
            inst fn get_mirrorZ() -> bool;
            inst fn get_numberOfElements() -> i32;
            abstract(16) fn get_transformGroupType() -> crate::GlobalNamespace::LightTransformGroupType;
            inst fn get_xTransforms() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Transform>>>;
            inst fn get_xTransformsCount() -> i32;
            inst fn get_yTransforms() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Transform>>>;
            inst fn get_yTransformsCount() -> i32;
            inst fn get_zTransforms() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Transform>>>;
            inst fn get_zTransformsCount() -> i32;
        }
    }
}
