use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DelegateList_1")]
cordl_type! {
    #[il2cpp("", "DelegateList`1", feature = "DelegateList_1")]
    class DelegateList_1<T>: __il::Il2CppObject {
        fields {
            pub m_acquireFunc: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Action_1<T>>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::System::Action_1<T>>>>>>,
            pub m_releaseFunc: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::System::Action_1<T>>>>>>,
            pub m_callbacks: __il::Gc<crate::System::Collections::Generic::LinkedList_1<__il::Gc<crate::System::Action_1<T>>>>,
            pub m_invoking: bool,
        }
        methods {
            inst fn Add(action: __il::Gc<crate::System::Action_1<T>>);
            inst fn Clear();
            static fn CreateWithGlobalCache() -> __il::Gc<crate::GlobalNamespace::DelegateList_1<T>>;
            inst fn Invoke(res: T);
            ctor fn New(acquireFunc: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Action_1<T>>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::System::Action_1<T>>>>>>, releaseFunc: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::System::Action_1<T>>>>>>);
            inst fn Remove(action: __il::Gc<crate::System::Action_1<T>>);
            inst fn _ctor(acquireFunc: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Action_1<T>>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::System::Action_1<T>>>>>>, releaseFunc: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::System::Action_1<T>>>>>>) = ".ctor";
            inst fn get_Count() -> i32;
        }
    }
}
