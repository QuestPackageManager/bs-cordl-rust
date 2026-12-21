use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleValueCollection")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleValueCollection", feature = "UnityEngine+UIElements+StyleValueCollection")]
    class StyleValueCollection: __il::Il2CppObject {
        fields {
            pub m_Values: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::StyleValue>>,
        }
        methods {
            inst fn GetStyleBackground(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) -> crate::UnityEngine::UIElements::StyleBackground;
            inst fn GetStyleBackgroundPosition(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) -> crate::UnityEngine::UIElements::StyleBackgroundPosition;
            inst fn GetStyleBackgroundRepeat(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) -> crate::UnityEngine::UIElements::StyleBackgroundRepeat;
            inst fn GetStyleColor(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) -> crate::UnityEngine::UIElements::StyleColor;
            inst fn GetStyleFloat(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) -> crate::UnityEngine::UIElements::StyleFloat;
            inst fn GetStyleFont(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) -> crate::UnityEngine::UIElements::StyleFont;
            inst fn GetStyleFontDefinition(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) -> crate::UnityEngine::UIElements::StyleFontDefinition;
            inst fn GetStyleInt(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) -> crate::UnityEngine::UIElements::StyleInt;
            inst fn GetStyleLength(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) -> crate::UnityEngine::UIElements::StyleLength;
            inst fn GetStyleMaterialDefinition(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) -> crate::UnityEngine::UIElements::StyleMaterialDefinition;
            inst fn GetStyleRatio(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) -> crate::UnityEngine::UIElements::StyleRatio;
            ctor fn New();
            inst fn SetStyleValue(value: crate::UnityEngine::UIElements::StyleSheets::StyleValue);
            inst fn TryGetStyleValue(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, value: __il::ByRefMut<crate::UnityEngine::UIElements::StyleSheets::StyleValue>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
