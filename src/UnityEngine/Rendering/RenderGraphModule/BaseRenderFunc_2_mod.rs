use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+BaseRenderFunc_2")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "BaseRenderFunc`2", feature = "UnityEngine+Rendering+RenderGraphModule+BaseRenderFunc_2")]
    class BaseRenderFunc_2<PassData, ContextType>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(data: PassData, renderGraphContext: ContextType, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(data: PassData, renderGraphContext: ContextType);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
