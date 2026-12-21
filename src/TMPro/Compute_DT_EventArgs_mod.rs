use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+Compute_DT_EventArgs")]
cordl_type! {
    #[il2cpp("TMPro", "Compute_DT_EventArgs", feature = "TMPro+Compute_DT_EventArgs")]
    class Compute_DT_EventArgs: __il::Il2CppObject {
        fields {
            pub EventType: crate::TMPro::Compute_DistanceTransform_EventTypes,
            pub ProgressPercentage: f32,
            pub Colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>,
        }
        methods {
            ctor fn New_Il2CppArray1(_cordl_type: crate::TMPro::Compute_DistanceTransform_EventTypes, colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>);
            ctor fn New_f32_0(_cordl_type: crate::TMPro::Compute_DistanceTransform_EventTypes, progress: f32);
            inst fn _ctor_Il2CppArray1(_cordl_type: crate::TMPro::Compute_DistanceTransform_EventTypes, colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>) = ".ctor";
            inst fn _ctor_f32_0(_cordl_type: crate::TMPro::Compute_DistanceTransform_EventTypes, progress: f32) = ".ctor";
        }
    }
}
