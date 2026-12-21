use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+BeforeRenderHelper")]
cordl_type! {
    #[il2cpp("UnityEngine", "BeforeRenderHelper", feature = "UnityEngine+BeforeRenderHelper")]
    class BeforeRenderHelper: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+BeforeRenderHelper+OrderBlock")]
            pub OrderBlock = crate::UnityEngine::BeforeRenderHelper_OrderBlock;
        }
        methods {
            static fn GetUpdateOrder(callback: __il::Gc<crate::UnityEngine::Events::UnityAction>) -> i32;
            static fn Invoke();
            static fn RegisterCallback(callback: __il::Gc<crate::UnityEngine::Events::UnityAction>);
            static fn UnregisterCallback(callback: __il::Gc<crate::UnityEngine::Events::UnityAction>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+BeforeRenderHelper+OrderBlock")]
cordl_type! {
    #[il2cpp("UnityEngine", "BeforeRenderHelper/OrderBlock", feature = "UnityEngine+BeforeRenderHelper+OrderBlock")]
    struct BeforeRenderHelper_OrderBlock {
        fields {
            pub order: i32,
            pub callback: __il::Gc<crate::UnityEngine::Events::UnityAction>,
        }
    }
}
