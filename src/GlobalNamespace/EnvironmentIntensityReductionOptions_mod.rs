use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentIntensityReductionOptions")]
cordl_type! {
    #[il2cpp("", "EnvironmentIntensityReductionOptions", feature = "EnvironmentIntensityReductionOptions")]
    class EnvironmentIntensityReductionOptions: __il::Il2CppObject {
        fields {
            pub _compressExpand: crate::GlobalNamespace::EnvironmentIntensityReductionOptions_CompressExpandReductionType,
            pub _rotateRings: crate::GlobalNamespace::EnvironmentIntensityReductionOptions_RotateRingsReductionType,
        }
        types {
            #[cfg(feature = "EnvironmentIntensityReductionOptions+CompressExpandReductionType")]
            pub CompressExpandReductionType = crate::GlobalNamespace::EnvironmentIntensityReductionOptions_CompressExpandReductionType;
            #[cfg(feature = "EnvironmentIntensityReductionOptions+RotateRingsReductionType")]
            pub RotateRingsReductionType = crate::GlobalNamespace::EnvironmentIntensityReductionOptions_RotateRingsReductionType;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_compressExpand() -> crate::GlobalNamespace::EnvironmentIntensityReductionOptions_CompressExpandReductionType;
            inst fn get_rotateRings() -> crate::GlobalNamespace::EnvironmentIntensityReductionOptions_RotateRingsReductionType;
        }
    }
}
#[cfg(feature = "cordl_class_EnvironmentIntensityReductionOptions+CompressExpandReductionType")]
cordl_type! {
    #[il2cpp("", "EnvironmentIntensityReductionOptions/CompressExpandReductionType")]
    enum EnvironmentIntensityReductionOptions_CompressExpandReductionType: i32 {
        Keep = 0i32,
        RemoveWithStrobeFilter = 1i32,
    }
}
#[cfg(feature = "cordl_class_EnvironmentIntensityReductionOptions+RotateRingsReductionType")]
cordl_type! {
    #[il2cpp("", "EnvironmentIntensityReductionOptions/RotateRingsReductionType")]
    enum EnvironmentIntensityReductionOptions_RotateRingsReductionType: i32 {
        Keep = 0i32,
        RemoveWithStrobeFilter = 1i32,
    }
}
