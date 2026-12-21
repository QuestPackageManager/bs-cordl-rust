use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheetUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleSheetUtility", feature = "UnityEngine+UIElements+StyleSheetUtility")]
    class StyleSheetUtility: __il::Il2CppObject {
        methods {
            static fn ConvertCamelToDash(camel: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ConvertDashToHungarian(dash: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ConvertDashToUpperNoSpace(dash: __il::Gc<__il::Il2CppString>, firstCase: bool, addSpace: bool) -> __il::Gc<__il::Il2CppString>;
            static fn CreateInstanceWithHideFlags() -> __il::Gc<crate::UnityEngine::UIElements::StyleSheet>;
            static fn GetDimensionUnitExportString(unit: crate::UnityEngine::UIElements::StyleSheets::Dimension_Unit) -> __il::Gc<__il::Il2CppString>;
            static fn GetEnumExportString(value: __il::Gc<crate::System::Enum>) -> __il::Gc<__il::Il2CppString>;
            static fn ToDimensionUnit_AngleUnit1(unit: crate::UnityEngine::UIElements::AngleUnit) -> crate::UnityEngine::UIElements::StyleSheets::Dimension_Unit = "ToDimensionUnit";
            static fn ToDimensionUnit_LengthUnit0(unit: crate::UnityEngine::UIElements::LengthUnit) -> crate::UnityEngine::UIElements::StyleSheets::Dimension_Unit = "ToDimensionUnit";
            static fn ToDimensionUnit_TimeUnit2(unit: crate::UnityEngine::UIElements::TimeUnit) -> crate::UnityEngine::UIElements::StyleSheets::Dimension_Unit = "ToDimensionUnit";
            static fn ToDimension_Angle1(angle: crate::UnityEngine::UIElements::Angle) -> crate::UnityEngine::UIElements::StyleSheets::Dimension = "ToDimension";
            static fn ToDimension_Length0(length: crate::UnityEngine::UIElements::Length) -> crate::UnityEngine::UIElements::StyleSheets::Dimension = "ToDimension";
            static fn ToDimension_TimeValue2(timeValue: crate::UnityEngine::UIElements::TimeValue) -> crate::UnityEngine::UIElements::StyleSheets::Dimension = "ToDimension";
            static fn TransferStylePropertyHandles(fromStyleSheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>, fromStyleProperty: __il::Gc<crate::UnityEngine::UIElements::StyleProperty>, toStyleSheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>, toStyleProperty: __il::Gc<crate::UnityEngine::UIElements::StyleProperty>);
        }
    }
}
