use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSemanticLabels")]
cordl_type! {
    #[il2cpp("", "OVRSemanticLabels", feature = "OVRSemanticLabels")]
    struct OVRSemanticLabels {
        implements {
            crate::GlobalNamespace::IOVRAnchorComponent_1<crate::GlobalNamespace::OVRSemanticLabels>,
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRSemanticLabels>,
        }
        fields {
            pub _Handle_k__BackingField: u64,
        }
        consts {
            DeprecationMessage: &'static str = "String-based labels are deprecated (v65). Please use the equivalent enum-based methods.";
        }
        types {
            #[cfg(feature = "OVRSemanticLabels+Classification")]
            pub Classification = crate::GlobalNamespace::OVRSemanticLabels_Classification;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRSemanticLabels0(other: crate::GlobalNamespace::OVRSemanticLabels) -> bool = "Equals";
            static fn FromApiLabel(singleLabel: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> crate::GlobalNamespace::OVRSemanticLabels_Classification;
            static fn FromApiString(apiLabels: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, classifications: __il::Gc<crate::System::Collections::Generic::ICollection_1<crate::GlobalNamespace::OVRSemanticLabels_Classification>>);
            inst fn GetClassifications(classifications: __il::Gc<crate::System::Collections::Generic::ICollection_1<crate::GlobalNamespace::OVRSemanticLabels_Classification>>);
            virtual(2) fn GetHashCode() -> i32;
            inst fn IOVRAnchorComponent_OVRSemanticLabels__FromAnchor(anchor: crate::GlobalNamespace::OVRAnchor) -> crate::GlobalNamespace::OVRSemanticLabels = "IOVRAnchorComponent<OVRSemanticLabels>.FromAnchor";
            inst fn IOVRAnchorComponent_OVRSemanticLabels__SetEnabledAsync(enabled: bool, timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool> = "IOVRAnchorComponent<OVRSemanticLabels>.SetEnabledAsync";
            inst fn IOVRAnchorComponent_OVRSemanticLabels__get_Handle() -> u64 = "IOVRAnchorComponent<OVRSemanticLabels>.get_Handle";
            inst fn IOVRAnchorComponent_OVRSemanticLabels__get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType = "IOVRAnchorComponent<OVRSemanticLabels>.get_Type";
            static fn ToApiLabel(classification: crate::GlobalNamespace::OVRSemanticLabels_Classification) -> __il::Gc<__il::Il2CppString>;
            static fn ToApiString(classifications: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::GlobalNamespace::OVRSemanticLabels_Classification>>) -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn _FromApiString_g__AddLabel_30_0(label: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, labels: __il::Gc<crate::System::Collections::Generic::ICollection_1<crate::GlobalNamespace::OVRSemanticLabels_Classification>>) = "<FromApiString>g__AddLabel|30_0";
            static fn _FromApiString_g__IndexOf_30_1(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, c: __il::Il2CppChar, start: i32) -> i32 = "<FromApiString>g__IndexOf|30_1";
            inst fn _ctor(anchor: crate::GlobalNamespace::OVRAnchor) = ".ctor";
            inst fn get_Handle() -> u64;
            inst fn get_IsEnabled() -> bool;
            inst fn get_IsNull() -> bool;
            inst fn get_Labels() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType;
            static fn op_Equality(lhs: crate::GlobalNamespace::OVRSemanticLabels, rhs: crate::GlobalNamespace::OVRSemanticLabels) -> bool;
            static fn op_Inequality(lhs: crate::GlobalNamespace::OVRSemanticLabels, rhs: crate::GlobalNamespace::OVRSemanticLabels) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRSemanticLabels+Classification")]
cordl_type! {
    #[il2cpp("", "OVRSemanticLabels/Classification")]
    enum OVRSemanticLabels_Classification: i32 {
        Bed = 9i32,
        Ceiling = 1i32,
        Couch = 4i32,
        DoorFrame = 5i32,
        Floor = 0i32,
        InvisibleWallFace = 15i32,
        Lamp = 11i32,
        Other = 7i32,
        Plant = 12i32,
        SceneMesh = 14i32,
        Screen = 10i32,
        Storage = 8i32,
        Table = 3i32,
        WallArt = 13i32,
        WallFace = 2i32,
        WindowFrame = 6i32,
    }
}
