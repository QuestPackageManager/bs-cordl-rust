use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+DynamicProxyMetaObject_1")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "DynamicProxyMetaObject`1", feature = "Newtonsoft+Json+Utilities+DynamicProxyMetaObject_1")]
    class DynamicProxyMetaObject_1<T>: crate::System::Dynamic::DynamicMetaObject {
        fields {
            pub _proxy: __il::Gc<crate::Newtonsoft::Json::Utilities::DynamicProxy_1<T>>,
        }
        types {
            #[cfg(feature = "Newtonsoft+Json+Utilities+DynamicProxyMetaObject_1+Fallback")]
            pub Fallback = crate::Newtonsoft::Json::Utilities::DynamicProxyMetaObject_1_Fallback<T>;
            #[cfg(feature = "Newtonsoft+Json+Utilities+DynamicProxyMetaObject_1+GetBinderAdapter")]
            pub GetBinderAdapter = crate::Newtonsoft::Json::Utilities::DynamicProxyMetaObject_1_GetBinderAdapter<T>;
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
            inst fn BuildCallMethodWithResult(methodName: __il::Gc<__il::Il2CppString>, binder: __il::Gc<crate::System::Dynamic::DynamicMetaObjectBinder>, args: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>, fallbackResult: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, fallbackInvoke: __il::Gc<crate::Newtonsoft::Json::Utilities::DynamicProxyMetaObject_1_Fallback<T>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            inst fn CallMethodNoResult(methodName: __il::Gc<__il::Il2CppString>, binder: __il::Gc<crate::System::Dynamic::DynamicMetaObjectBinder>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>, fallback: __il::Gc<crate::Newtonsoft::Json::Utilities::DynamicProxyMetaObject_1_Fallback<T>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            inst fn CallMethodReturnLast(methodName: __il::Gc<__il::Il2CppString>, binder: __il::Gc<crate::System::Dynamic::DynamicMetaObjectBinder>, args: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>, fallback: __il::Gc<crate::Newtonsoft::Json::Utilities::DynamicProxyMetaObject_1_Fallback<T>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            inst fn CallMethodWithResult(methodName: __il::Gc<__il::Il2CppString>, binder: __il::Gc<crate::System::Dynamic::DynamicMetaObjectBinder>, args: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>, fallback: __il::Gc<crate::Newtonsoft::Json::Utilities::DynamicProxyMetaObject_1_Fallback<T>>, fallbackInvoke: __il::Gc<crate::Newtonsoft::Json::Utilities::DynamicProxyMetaObject_1_Fallback<T>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            static fn Constant(binder: __il::Gc<crate::System::Dynamic::DynamicMetaObjectBinder>) -> __il::Gc<crate::System::Linq::Expressions::ConstantExpression>;
            static fn GetArgArray_DynamicMetaObject1(args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>, value: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>> = "GetArgArray";
            static fn GetArgArray_Il2CppArray0(args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>> = "GetArgArray";
            static fn GetArgs(args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>;
            virtual(16) fn GetDynamicMemberNames() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            inst fn GetRestrictions() -> __il::Gc<crate::System::Dynamic::BindingRestrictions>;
            inst fn IsOverridden(method: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, value: T, proxy: __il::Gc<crate::Newtonsoft::Json::Utilities::DynamicProxy_1<T>>);
            inst fn _ctor(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, value: T, proxy: __il::Gc<crate::Newtonsoft::Json::Utilities::DynamicProxy_1<T>>) = ".ctor";
            static fn get_NoArgs() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Expression>>>;
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+DynamicProxyMetaObject_1+Fallback")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "DynamicProxyMetaObject`1/Fallback", feature = "Newtonsoft+Json+Utilities+DynamicProxyMetaObject_1+Fallback")]
    class DynamicProxyMetaObject_1_Fallback<T>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(errorSuggestion: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            virtual(13) fn Invoke(errorSuggestion: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+DynamicProxyMetaObject_1+GetBinderAdapter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "DynamicProxyMetaObject`1/GetBinderAdapter", feature = "Newtonsoft+Json+Utilities+DynamicProxyMetaObject_1+GetBinderAdapter")]
    class DynamicProxyMetaObject_1_GetBinderAdapter<T>: crate::System::Dynamic::GetMemberBinder {
        methods {
            virtual(9) fn FallbackGetMember(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, errorSuggestion: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            ctor fn New(binder: __il::Gc<crate::System::Dynamic::InvokeMemberBinder>);
            inst fn _ctor(binder: __il::Gc<crate::System::Dynamic::InvokeMemberBinder>) = ".ctor";
        }
    }
}
