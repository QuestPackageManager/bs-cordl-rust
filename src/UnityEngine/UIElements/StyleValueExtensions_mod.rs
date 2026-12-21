use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleValueExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleValueExtensions", feature = "UnityEngine+UIElements+StyleValueExtensions")]
    class StyleValueExtensions: __il::Il2CppObject {
        methods {
            static fn CopyFrom<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, other: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
            static fn DebugString<T>(styleValue: __il::Gc<crate::UnityEngine::UIElements::IStyleValue_1<T>>) -> __il::Gc<__il::Il2CppString>;
            static fn ToLayoutValue(length: crate::UnityEngine::UIElements::Length) -> crate::UnityEngine::UIElements::Layout::LayoutValue;
            static fn ToLength_StyleKeyword0(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::Length = "ToLength";
            static fn ToLength_StyleLength1(styleLength: crate::UnityEngine::UIElements::StyleLength) -> crate::UnityEngine::UIElements::Length = "ToLength";
            static fn ToRotate(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::Rotate;
            static fn ToScale(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::Scale;
            static fn ToStyleRatio(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::StyleRatio;
            static fn ToTextAutoSize(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::TextAutoSize;
            static fn ToTranslate(keyword: crate::UnityEngine::UIElements::StyleKeyword) -> crate::UnityEngine::UIElements::Translate;
        }
    }
}
