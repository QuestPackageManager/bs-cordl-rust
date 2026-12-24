use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ZenjectSafeBehaviour")]
cordl_type! {
    #[il2cpp("", "ZenjectSafeBehaviour", feature = "ZenjectSafeBehaviour")]
    class ZenjectSafeBehaviour: crate::UnityEngine::MonoBehaviour, contract = ZenjectSafeBehaviour_Methods, marker = UnityObject {
        fields {
            pub _isInjected: bool,
            pub _wasOnEnableCalled: bool,
        }
        methods {
            inst fn Inject();
            ctor fn New();
            inst fn OnEnable();
            virtual(4) fn OnEnablePostInjection();
            inst fn TryInvokeOnEnablePostInjection();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn __zenInjectMethod0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
