use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CompletableViewController")]
cordl_type! {
    #[il2cpp("", "CompletableViewController", feature = "CompletableViewController")]
    class CompletableViewController: crate::HMUI::ViewController, contract = CompletableViewController_Methods, marker = UnityObject {
        fields {
            pub _taskCompletionSource: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<i32>>,
        }
        methods {
            inst fn Complete();
            ctor fn New();
            inst fn ResetCompletion();
            inst fn WaitForCompletionAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(9) fn __Activate(addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
