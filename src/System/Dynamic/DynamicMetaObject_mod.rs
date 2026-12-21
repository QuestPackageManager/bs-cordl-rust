use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+DynamicMetaObject")]
cordl_type! {
    #[il2cpp("System.Dynamic", "DynamicMetaObject", feature = "System+Dynamic+DynamicMetaObject")]
    class DynamicMetaObject: __il::Il2CppObject {
        fields {
            pub _value: __il::Gc<__il::Il2CppObject>,
            pub _Expression_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _Restrictions_k__BackingField: __il::Gc<crate::System::Dynamic::BindingRestrictions>,
        }
        methods {
            virtual(15) fn BindBinaryOperation(binder: __il::Gc<crate::System::Dynamic::BinaryOperationBinder>, arg: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            virtual(4) fn BindConvert(binder: __il::Gc<crate::System::Dynamic::ConvertBinder>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            virtual(13) fn BindCreateInstance(binder: __il::Gc<crate::System::Dynamic::CreateInstanceBinder>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            virtual(10) fn BindDeleteIndex(binder: __il::Gc<crate::System::Dynamic::DeleteIndexBinder>, indexes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            virtual(7) fn BindDeleteMember(binder: __il::Gc<crate::System::Dynamic::DeleteMemberBinder>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            virtual(8) fn BindGetIndex(binder: __il::Gc<crate::System::Dynamic::GetIndexBinder>, indexes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            virtual(5) fn BindGetMember(binder: __il::Gc<crate::System::Dynamic::GetMemberBinder>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            virtual(12) fn BindInvoke(binder: __il::Gc<crate::System::Dynamic::InvokeBinder>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            virtual(11) fn BindInvokeMember(binder: __il::Gc<crate::System::Dynamic::InvokeMemberBinder>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            virtual(9) fn BindSetIndex(binder: __il::Gc<crate::System::Dynamic::SetIndexBinder>, indexes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>, value: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            virtual(6) fn BindSetMember(binder: __il::Gc<crate::System::Dynamic::SetMemberBinder>, value: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            virtual(14) fn BindUnaryOperation(binder: __il::Gc<crate::System::Dynamic::UnaryOperationBinder>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            static fn Create(value: __il::Gc<__il::Il2CppObject>, expression: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            virtual(16) fn GetDynamicMemberNames() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            ctor fn New_Expression_BindingRestrictions0(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, restrictions: __il::Gc<crate::System::Dynamic::BindingRestrictions>);
            ctor fn New_Il2CppObject1(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, restrictions: __il::Gc<crate::System::Dynamic::BindingRestrictions>, value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor_Expression_BindingRestrictions0(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, restrictions: __il::Gc<crate::System::Dynamic::BindingRestrictions>) = ".ctor";
            inst fn _ctor_Il2CppObject1(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, restrictions: __il::Gc<crate::System::Dynamic::BindingRestrictions>, value: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_Expression() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_HasValue() -> bool;
            inst fn get_LimitType() -> __il::Gc<crate::System::Type>;
            inst fn get_Restrictions() -> __il::Gc<crate::System::Dynamic::BindingRestrictions>;
            inst fn get_RuntimeType() -> __il::Gc<crate::System::Type>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
