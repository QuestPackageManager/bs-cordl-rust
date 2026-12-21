use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceCullerBurst")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceCullerBurst", feature = "UnityEngine+Rendering+InstanceCullerBurst")]
    class InstanceCullerBurst: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+InstanceCullerBurst+SetupCullingJobInput_0000014D_BurstDirectCall")]
            pub SetupCullingJobInput_0000014D_BurstDirectCall = crate::UnityEngine::Rendering::InstanceCullerBurst_SetupCullingJobInput_0000014D_BurstDirectCall;
            #[cfg(feature = "UnityEngine+Rendering+InstanceCullerBurst+SetupCullingJobInput_0000014D_PostfixBurstDelegate")]
            pub SetupCullingJobInput_0000014D_PostfixBurstDelegate = crate::UnityEngine::Rendering::InstanceCullerBurst_SetupCullingJobInput_0000014D_PostfixBurstDelegate;
        }
        methods {
            static fn SetupCullingJobInput(lodBias: f32, meshLodThreshold: f32, context: __il::Gc<__il::Il2CppObject>, receiverPlanes: __il::Gc<__il::Il2CppObject>, receiverSphereCuller: __il::Gc<__il::Il2CppObject>, frustumPlaneCuller: __il::Gc<__il::Il2CppObject>, screenRelativeMetric: __il::Gc<__il::Il2CppObject>, meshLodConstant: __il::Gc<__il::Il2CppObject>);
            static fn SetupCullingJobInput_BurstManaged(lodBias: f32, meshLodThreshold: f32, context: __il::Gc<__il::Il2CppObject>, receiverPlanes: __il::Gc<__il::Il2CppObject>, receiverSphereCuller: __il::Gc<__il::Il2CppObject>, frustumPlaneCuller: __il::Gc<__il::Il2CppObject>, screenRelativeMetric: __il::Gc<__il::Il2CppObject>, meshLodConstant: __il::Gc<__il::Il2CppObject>) = "SetupCullingJobInput$BurstManaged";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceCullerBurst+SetupCullingJobInput_0000014D_BurstDirectCall"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceCullerBurst/SetupCullingJobInput_0000014D$BurstDirectCall", feature = "UnityEngine+Rendering+InstanceCullerBurst+SetupCullingJobInput_0000014D_BurstDirectCall")]
    class InstanceCullerBurst_SetupCullingJobInput_0000014D_BurstDirectCall: __il::Il2CppObject {
        methods {
            static fn GetFunctionPointer() -> crate::System::IntPtr;
            static fn GetFunctionPointerDiscard(arg0: __il::ByRefMut<crate::System::IntPtr>);
            static fn Invoke(lodBias: f32, meshLodThreshold: f32, context: __il::Gc<__il::Il2CppObject>, receiverPlanes: __il::Gc<__il::Il2CppObject>, receiverSphereCuller: __il::Gc<__il::Il2CppObject>, frustumPlaneCuller: __il::Gc<__il::Il2CppObject>, screenRelativeMetric: __il::Gc<__il::Il2CppObject>, meshLodConstant: __il::Gc<__il::Il2CppObject>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceCullerBurst+SetupCullingJobInput_0000014D_PostfixBurstDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceCullerBurst/SetupCullingJobInput_0000014D$PostfixBurstDelegate", feature = "UnityEngine+Rendering+InstanceCullerBurst+SetupCullingJobInput_0000014D_PostfixBurstDelegate")]
    class InstanceCullerBurst_SetupCullingJobInput_0000014D_PostfixBurstDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(lodBias: f32, meshLodThreshold: f32, context: __il::Gc<__il::Il2CppObject>, receiverPlanes: __il::Gc<__il::Il2CppObject>, receiverSphereCuller: __il::Gc<__il::Il2CppObject>, frustumPlaneCuller: __il::Gc<__il::Il2CppObject>, screenRelativeMetric: __il::Gc<__il::Il2CppObject>, meshLodConstant: __il::Gc<__il::Il2CppObject>, arg8: __il::Gc<crate::System::AsyncCallback>, arg9: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(arg0: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(lodBias: f32, meshLodThreshold: f32, context: __il::Gc<__il::Il2CppObject>, receiverPlanes: __il::Gc<__il::Il2CppObject>, receiverSphereCuller: __il::Gc<__il::Il2CppObject>, frustumPlaneCuller: __il::Gc<__il::Il2CppObject>, screenRelativeMetric: __il::Gc<__il::Il2CppObject>, meshLodConstant: __il::Gc<__il::Il2CppObject>);
            ctor fn New(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr);
            inst fn _ctor(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr) = ".ctor";
        }
    }
}
