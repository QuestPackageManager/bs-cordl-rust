use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+BaseInvokableCall")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "BaseInvokableCall", feature = "UnityEngine+Events+BaseInvokableCall")]
    class BaseInvokableCall: __il::Il2CppObject, contract = BaseInvokableCall_Methods {
        methods {
            static fn AllowInvoke(delegate: __il::Gc<crate::System::Delegate>) -> bool;
            abstract(5) fn Find(targetObj: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> bool;
            abstract(4) fn Invoke(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            ctor fn New_0();
            ctor fn New_Il2CppObject_MethodInfo1(target: __il::Gc<__il::Il2CppObject>, function: __il::Gc<crate::System::Reflection::MethodInfo>);
            static fn ThrowOnInvalidArg<T>(arg: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppObject_MethodInfo1(target: __il::Gc<__il::Il2CppObject>, function: __il::Gc<crate::System::Reflection::MethodInfo>) = ".ctor";
        }
    }
}
