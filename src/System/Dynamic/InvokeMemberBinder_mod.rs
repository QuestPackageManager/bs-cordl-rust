use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+InvokeMemberBinder")]
cordl_type! {
    #[il2cpp("System.Dynamic", "InvokeMemberBinder", feature = "System+Dynamic+InvokeMemberBinder")]
    class InvokeMemberBinder: crate::System::Dynamic::DynamicMetaObjectBinder, contract = InvokeMemberBinder_Methods {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IgnoreCase_k__BackingField: bool,
        }
        methods {
            inst fn Bind(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            abstract(10) fn FallbackInvoke(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>, errorSuggestion: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            abstract(9) fn FallbackInvokeMember_DynamicMetaObject1(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>, errorSuggestion: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackInvokeMember";
            inst fn FallbackInvokeMember_DynamicMetaObject_Il2CppArray0(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackInvokeMember";
            inst fn get_IgnoreCase() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
