use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentSizeData")]
cordl_type! {
    #[il2cpp("", "EnvironmentSizeData", feature = "EnvironmentSizeData")]
    class EnvironmentSizeData: __il::Il2CppObject {
        fields {
            pub _floorType: crate::GlobalNamespace::EnvironmentSizeData_FloorType,
            pub _ceilingType: crate::GlobalNamespace::EnvironmentSizeData_CeilingType,
            pub _trackLaneType: crate::GlobalNamespace::EnvironmentSizeData_TrackLaneType,
        }
        types {
            #[cfg(feature = "EnvironmentSizeData+CeilingType")]
            pub CeilingType = crate::GlobalNamespace::EnvironmentSizeData_CeilingType;
            #[cfg(feature = "EnvironmentSizeData+FloorType")]
            pub FloorType = crate::GlobalNamespace::EnvironmentSizeData_FloorType;
            #[cfg(feature = "EnvironmentSizeData+TrackLaneType")]
            pub TrackLaneType = crate::GlobalNamespace::EnvironmentSizeData_TrackLaneType;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_ceilingType() -> crate::GlobalNamespace::EnvironmentSizeData_CeilingType;
            inst fn get_floorType() -> crate::GlobalNamespace::EnvironmentSizeData_FloorType;
            inst fn get_trackLaneType() -> crate::GlobalNamespace::EnvironmentSizeData_TrackLaneType;
        }
    }
}
#[cfg(feature = "cordl_class_EnvironmentSizeData+CeilingType")]
cordl_type! {
    #[il2cpp("", "EnvironmentSizeData/CeilingType")]
    enum EnvironmentSizeData_CeilingType: i32 {
        LowCeiling = 1i32,
        NoCeiling = 0i32,
    }
}
#[cfg(feature = "cordl_class_EnvironmentSizeData+FloorType")]
cordl_type! {
    #[il2cpp("", "EnvironmentSizeData/FloorType")]
    enum EnvironmentSizeData_FloorType: i32 {
        CloseTo0 = 1i32,
        NoFloor = 0i32,
    }
}
#[cfg(feature = "cordl_class_EnvironmentSizeData+TrackLaneType")]
cordl_type! {
    #[il2cpp("", "EnvironmentSizeData/TrackLaneType")]
    enum EnvironmentSizeData_TrackLaneType: i32 {
        None = 0i32,
        Normal = 1i32,
    }
}
