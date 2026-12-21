use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+CachedInvokableCall_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "CachedInvokableCall`1", feature = "UnityEngine+Events+CachedInvokableCall_1")]
    class CachedInvokableCall_1<T>: crate::UnityEngine::Events::InvokableCall_1<T> {
        fields {
            pub m_Arg1: T,
        }
        methods {
            virtual(4) fn Invoke_Il2CppArray0(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "Invoke";
            virtual(6) fn Invoke_T1(arg0: T) = "Invoke";
            ctor fn New(target: __il::Gc<crate::UnityEngine::Object>, theFunction: __il::Gc<crate::System::Reflection::MethodInfo>, argument: T);
            inst fn _ctor(target: __il::Gc<crate::UnityEngine::Object>, theFunction: __il::Gc<crate::System::Reflection::MethodInfo>, argument: T) = ".ctor";
        }
    }
}
