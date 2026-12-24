use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIRenderer")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIRenderer", feature = "UnityEngine+UIElements+UIRenderer")]
    class UIRenderer: crate::UnityEngine::Renderer, marker = UnityObject {
        fields {
            pub commandLists: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UIR::CommandList>>>>>,
            pub skipRendering: bool,
        }
        methods {
            inst fn AddDrawCallData(safeFrameIndex: i32, cmdListIndex: i32, mat: __il::Gc<crate::UnityEngine::Material>, textureSlotCount: u32, forceRenderType: u32);
            static fn AddDrawCallData_Injected(_unity_self: crate::System::IntPtr, safeFrameIndex: i32, cmdListIndex: i32, mat: crate::System::IntPtr, textureSlotCount: u32, forceRenderType: u32);
            ctor fn New();
            static fn OnRenderNodeExecute(renderer: __il::Gc<crate::UnityEngine::UIElements::UIRenderer>, safeFrameIndex: i32, cmdListIndex: i32);
            inst fn ResetDrawCallData();
            static fn ResetDrawCallData_Injected(_unity_self: crate::System::IntPtr);
            inst fn _ctor() = ".ctor";
        }
    }
}
