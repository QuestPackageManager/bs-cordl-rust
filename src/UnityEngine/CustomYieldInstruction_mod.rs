use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CustomYieldInstruction")]
cordl_type! {
    #[il2cpp("UnityEngine", "CustomYieldInstruction", feature = "UnityEngine+CustomYieldInstruction")]
    class CustomYieldInstruction: __il::Il2CppObject, contract = CustomYieldInstruction_Methods {
        implements {
            crate::System::Collections::IEnumerator,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New();
            virtual(8) fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
            abstract(7) fn get_keepWaiting() -> bool;
        }
    }
}
