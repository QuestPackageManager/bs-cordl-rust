use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+Syntax+ExpressionMultiplier")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets.Syntax", "ExpressionMultiplier", feature = "UnityEngine+UIElements+StyleSheets+Syntax+ExpressionMultiplier")]
    struct ExpressionMultiplier {
        fields {
            pub m_Type: crate::UnityEngine::UIElements::StyleSheets::Syntax::ExpressionMultiplierType,
            pub min: i32,
            pub max: i32,
        }
        consts {
            Infinity: i32 = 100i32;
        }
        methods {
            inst fn SetType(value: crate::UnityEngine::UIElements::StyleSheets::Syntax::ExpressionMultiplierType);
            inst fn _ctor(_cordl_type: crate::UnityEngine::UIElements::StyleSheets::Syntax::ExpressionMultiplierType) = ".ctor";
            inst fn get_type() -> crate::UnityEngine::UIElements::StyleSheets::Syntax::ExpressionMultiplierType;
            inst fn set_type(value: crate::UnityEngine::UIElements::StyleSheets::Syntax::ExpressionMultiplierType);
        }
    }
}
