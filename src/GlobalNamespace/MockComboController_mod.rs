use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockComboController")]
cordl_type! {
    #[il2cpp("", "MockComboController", feature = "MockComboController")]
    class MockComboController: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IComboController,
        }
        fields {
            pub comboDidChangeEvent: __il::Gc<crate::System::Action_1<i32>>,
            pub comboBreakingEventHappenedEvent: __il::Gc<crate::System::Action>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_comboBreakingEventHappenedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_comboDidChangeEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn remove_comboBreakingEventHappenedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_comboDidChangeEvent(value: __il::Gc<crate::System::Action_1<i32>>);
        }
    }
}
