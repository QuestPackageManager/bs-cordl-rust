use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRCustomFace")]
cordl_type! {
    #[il2cpp("", "OVRCustomFace", feature = "OVRCustomFace")]
    class OVRCustomFace: crate::GlobalNamespace::OVRFace, marker = UnityObject {
        fields {
            pub _mappings: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRFaceExpressions_FaceExpression>>,
            pub retargetingType: crate::GlobalNamespace::OVRCustomFace_RetargetingType,
            pub _allowDuplicateMapping: bool,
        }
        types {
            #[cfg(feature = "OVRCustomFace+RetargetingType")]
            pub RetargetingType = crate::GlobalNamespace::OVRCustomFace_RetargetingType;
        }
        methods {
            virtual(9) fn GetCustomBlendShapeNameAndExpressionPairs() -> crate::System::ValueTuple_2<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRFaceExpressions_FaceExpression>>>;
            virtual(7) fn GetFaceExpression(blendShapeIndex: i32) -> crate::GlobalNamespace::OVRFaceExpressions_FaceExpression;
            ctor fn New();
            virtual(5) fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_AllowDuplicateMapping() -> bool;
            inst fn get_Mappings() -> __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRFaceExpressions_FaceExpression>>;
            inst fn get_RetargetingValue() -> crate::GlobalNamespace::OVRCustomFace_RetargetingType;
            inst fn set_AllowDuplicateMapping(value: bool);
            inst fn set_Mappings(value: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRFaceExpressions_FaceExpression>>);
            inst fn set_RetargetingValue(value: crate::GlobalNamespace::OVRCustomFace_RetargetingType);
        }
    }
}
#[cfg(feature = "cordl_class_OVRCustomFace+RetargetingType")]
cordl_type! {
    #[il2cpp("", "OVRCustomFace/RetargetingType")]
    enum OVRCustomFace_RetargetingType: i32 {
        Custom = 1i32,
        OculusFace = 0i32,
    }
}
