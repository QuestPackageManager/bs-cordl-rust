use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+Dimension")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "Dimension", feature = "UnityEngine+UIElements+StyleSheets+Dimension")]
    struct Dimension {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleSheets::Dimension>,
        }
        fields {
            pub unit: crate::UnityEngine::UIElements::StyleSheets::Dimension_Unit,
            pub value: f32,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+StyleSheets+Dimension+Unit")]
            pub Unit = crate::UnityEngine::UIElements::StyleSheets::Dimension_Unit;
        }
        methods {
            inst fn Equals_Dimension0(other: crate::UnityEngine::UIElements::StyleSheets::Dimension) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsAngle() -> bool;
            inst fn IsLength() -> bool;
            inst fn IsTimeValue() -> bool;
            inst fn ToAngle() -> crate::UnityEngine::UIElements::Angle;
            inst fn ToLength() -> crate::UnityEngine::UIElements::Length;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn ToTime() -> crate::UnityEngine::UIElements::TimeValue;
            inst fn _ctor(value: f32, unit: crate::UnityEngine::UIElements::StyleSheets::Dimension_Unit) = ".ctor";
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleSheets::Dimension, rhs: crate::UnityEngine::UIElements::StyleSheets::Dimension) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+Dimension+Unit")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "Dimension/Unit")]
    enum Dimension_Unit: i32 {
        Degree = 5i32,
        Gradian = 6i32,
        Millisecond = 4i32,
        Percent = 2i32,
        Pixel = 1i32,
        Radian = 7i32,
        Second = 3i32,
        Turn = 8i32,
        Unitless = 0i32,
    }
}
