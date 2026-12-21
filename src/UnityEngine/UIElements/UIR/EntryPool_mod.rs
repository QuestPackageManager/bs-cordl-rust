use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+EntryPool")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "EntryPool", feature = "UnityEngine+UIElements+UIR+EntryPool")]
    class EntryPool: __il::Il2CppObject {
        fields {
            pub m_ThreadEntries: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<crate::UnityEngine::UIElements::UIR::Entry>>>>>,
            pub m_SharedPool: __il::Gc<crate::UnityEngine::UIElements::UIR::ImplicitPool_1<__il::Gc<crate::UnityEngine::UIElements::UIR::Entry>>>,
        }
        consts {
            k_StackSize: i32 = 128i32;
        }
        methods {
            inst fn Get() -> __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>;
            ctor fn New(maxCapacity: i32);
            inst fn ReturnAll();
            inst fn _ctor(maxCapacity: i32) = ".ctor";
        }
    }
}
