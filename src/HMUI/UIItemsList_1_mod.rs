use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+UIItemsList_1")]
cordl_type! {
    #[il2cpp("HMUI", "UIItemsList`1", feature = "HMUI+UIItemsList_1")]
    class UIItemsList_1<T>: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _prefab: T,
            pub _itemsContainer: __il::Gc<crate::UnityEngine::Transform>,
            pub _insertInTheBeginning: bool,
            pub _items: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
        }
        types {
            #[cfg(feature = "HMUI+UIItemsList_1+DataCallback")]
            pub DataCallback = crate::HMUI::UIItemsList_1_DataCallback<T>;
        }
        methods {
            ctor fn New();
            inst fn SetData(numberOfElements: i32, dataCallback: __il::Gc<crate::HMUI::UIItemsList_1_DataCallback<T>>);
            inst fn _ctor() = ".ctor";
            inst fn get_items() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+UIItemsList_1+DataCallback")]
cordl_type! {
    #[il2cpp("HMUI", "UIItemsList`1/DataCallback", feature = "HMUI+UIItemsList_1+DataCallback")]
    class UIItemsList_1_DataCallback<T>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(idx: i32, item: T, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(idx: i32, item: T);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
