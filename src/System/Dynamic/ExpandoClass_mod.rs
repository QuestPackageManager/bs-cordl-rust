use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+ExpandoClass")]
cordl_type! {
    #[il2cpp("System.Dynamic", "ExpandoClass", feature = "System+Dynamic+ExpandoClass")]
    class ExpandoClass: __il::Il2CppObject {
        fields {
            pub _keys: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _hashCode: i32,
            pub _transitions: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::WeakReference>>>>>,
        }
        methods {
            inst fn FindNewClass(newKey: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Dynamic::ExpandoClass>;
            inst fn GetTransitionList(hashCode: i32) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::WeakReference>>>;
            inst fn GetValueIndex(name: __il::Gc<__il::Il2CppString>, caseInsensitive: bool, obj: __il::Gc<crate::System::Dynamic::ExpandoObject>) -> i32;
            inst fn GetValueIndexCaseInsensitive(name: __il::Gc<__il::Il2CppString>, obj: __il::Gc<crate::System::Dynamic::ExpandoObject>) -> i32;
            inst fn GetValueIndexCaseSensitive(name: __il::Gc<__il::Il2CppString>) -> i32;
            ctor fn New_0();
            ctor fn New_Il2CppArray_i32_1(keys: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, hashCode: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray_i32_1(keys: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, hashCode: i32) = ".ctor";
            inst fn get_Keys() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
