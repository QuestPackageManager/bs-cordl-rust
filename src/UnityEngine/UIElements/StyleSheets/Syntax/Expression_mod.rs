use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+Syntax+Expression")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets.Syntax", "Expression", feature = "UnityEngine+UIElements+StyleSheets+Syntax+Expression")]
    class Expression: __il::Il2CppObject {
        fields {
            pub _cordl_type: crate::UnityEngine::UIElements::StyleSheets::Syntax::ExpressionType,
            pub multiplier: crate::UnityEngine::UIElements::StyleSheets::Syntax::ExpressionMultiplier,
            pub dataType: crate::UnityEngine::UIElements::StyleSheets::Syntax::DataType,
            pub combinator: crate::UnityEngine::UIElements::StyleSheets::Syntax::ExpressionCombinator,
            pub subExpressions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleSheets::Syntax::Expression>>>,
            pub min: f32,
            pub max: f32,
            pub keyword: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(_cordl_type: crate::UnityEngine::UIElements::StyleSheets::Syntax::ExpressionType);
            inst fn _ctor(_cordl_type: crate::UnityEngine::UIElements::StyleSheets::Syntax::ExpressionType) = ".ctor";
        }
    }
}
