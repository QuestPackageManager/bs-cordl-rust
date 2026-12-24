use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerConditionalActiveByLayout")]
cordl_type! {
    #[il2cpp("", "MultiplayerConditionalActiveByLayout", feature = "MultiplayerConditionalActiveByLayout")]
    class MultiplayerConditionalActiveByLayout: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _condition: crate::GlobalNamespace::MultiplayerConditionalActiveByLayout_Condition,
            pub _layout: crate::GlobalNamespace::MultiplayerPlayerLayout,
            pub _layoutProvider: __il::Gc<crate::GlobalNamespace::MultiplayerLayoutProvider>,
        }
        types {
            #[cfg(feature = "MultiplayerConditionalActiveByLayout+Condition")]
            pub Condition = crate::GlobalNamespace::MultiplayerConditionalActiveByLayout_Condition;
        }
        methods {
            inst fn HandlePlayersLayoutWasCalculated(layout: crate::GlobalNamespace::MultiplayerPlayerLayout, playersCount: i32);
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerConditionalActiveByLayout+Condition")]
cordl_type! {
    #[il2cpp("", "MultiplayerConditionalActiveByLayout/Condition")]
    enum MultiplayerConditionalActiveByLayout_Condition: i32 {
        HideIf = 1i32,
        ShowIf = 0i32,
    }
}
