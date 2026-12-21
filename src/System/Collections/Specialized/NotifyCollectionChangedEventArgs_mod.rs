use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Specialized+NotifyCollectionChangedEventArgs")]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "NotifyCollectionChangedEventArgs", feature = "System+Collections+Specialized+NotifyCollectionChangedEventArgs")]
    class NotifyCollectionChangedEventArgs: crate::System::EventArgs {
        fields {
            pub _action: crate::System::Collections::Specialized::NotifyCollectionChangedAction,
            pub _newItems: __il::Gc<crate::System::Collections::IList>,
            pub _oldItems: __il::Gc<crate::System::Collections::IList>,
            pub _newStartingIndex: i32,
            pub _oldStartingIndex: i32,
        }
        methods {
            inst fn InitializeAdd(action: crate::System::Collections::Specialized::NotifyCollectionChangedAction, newItems: __il::Gc<crate::System::Collections::IList>, newStartingIndex: i32);
            inst fn InitializeAddOrRemove(action: crate::System::Collections::Specialized::NotifyCollectionChangedAction, changedItems: __il::Gc<crate::System::Collections::IList>, startingIndex: i32);
            inst fn InitializeMoveOrReplace(action: crate::System::Collections::Specialized::NotifyCollectionChangedAction, newItems: __il::Gc<crate::System::Collections::IList>, oldItems: __il::Gc<crate::System::Collections::IList>, startingIndex: i32, oldStartingIndex: i32);
            inst fn InitializeRemove(action: crate::System::Collections::Specialized::NotifyCollectionChangedAction, oldItems: __il::Gc<crate::System::Collections::IList>, oldStartingIndex: i32);
            ctor fn New_IList_IList_i32_3(action: crate::System::Collections::Specialized::NotifyCollectionChangedAction, newItems: __il::Gc<crate::System::Collections::IList>, oldItems: __il::Gc<crate::System::Collections::IList>, startingIndex: i32);
            ctor fn New_Il2CppObject_Il2CppObject_i32_2(action: crate::System::Collections::Specialized::NotifyCollectionChangedAction, newItem: __il::Gc<__il::Il2CppObject>, oldItem: __il::Gc<__il::Il2CppObject>, index: i32);
            ctor fn New_Il2CppObject_i32_1(action: crate::System::Collections::Specialized::NotifyCollectionChangedAction, changedItem: __il::Gc<__il::Il2CppObject>, index: i32);
            ctor fn New_NotifyCollectionChangedAction0(action: crate::System::Collections::Specialized::NotifyCollectionChangedAction);
            inst fn _ctor_IList_IList_i32_3(action: crate::System::Collections::Specialized::NotifyCollectionChangedAction, newItems: __il::Gc<crate::System::Collections::IList>, oldItems: __il::Gc<crate::System::Collections::IList>, startingIndex: i32) = ".ctor";
            inst fn _ctor_Il2CppObject_Il2CppObject_i32_2(action: crate::System::Collections::Specialized::NotifyCollectionChangedAction, newItem: __il::Gc<__il::Il2CppObject>, oldItem: __il::Gc<__il::Il2CppObject>, index: i32) = ".ctor";
            inst fn _ctor_Il2CppObject_i32_1(action: crate::System::Collections::Specialized::NotifyCollectionChangedAction, changedItem: __il::Gc<__il::Il2CppObject>, index: i32) = ".ctor";
            inst fn _ctor_NotifyCollectionChangedAction0(action: crate::System::Collections::Specialized::NotifyCollectionChangedAction) = ".ctor";
        }
    }
}
