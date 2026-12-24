use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CompletableViewController_1")]
cordl_type! {
    #[il2cpp("", "CompletableViewController`1", feature = "CompletableViewController_1")]
    class CompletableViewController_1<T>: crate::HMUI::ViewController, contract = CompletableViewController_1_Methods, marker = UnityObject {
        fields {
            pub _taskCompletionSource: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<T>>,
        }
        methods {
            inst fn Complete(result: T);
            ctor fn New();
            inst fn ResetCompletion();
            inst fn WaitForCompletionAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>>;
            virtual(9) fn __Activate(addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
