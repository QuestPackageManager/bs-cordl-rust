use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+CallSiteBinder")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "CallSiteBinder", feature = "System+Runtime+CompilerServices+CallSiteBinder")]
    class CallSiteBinder: __il::Il2CppObject, contract = CallSiteBinder_Methods {
        fields {
            pub Cache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<__il::Il2CppObject>>>,
        }
        types {
            #[cfg(feature = "System+Runtime+CompilerServices+CallSiteBinder+LambdaSignature_1")]
            pub LambdaSignature_1<T> = crate::System::Runtime::CompilerServices::CallSiteBinder_LambdaSignature_1<T>;
        }
        methods {
            abstract(4) fn Bind(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, parameters: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>, returnLabel: __il::Gc<crate::System::Linq::Expressions::LabelTarget>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn BindCore<T>(site: __il::Gc<crate::System::Runtime::CompilerServices::CallSite_1<T>>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> T;
            virtual(5) fn BindDelegate<T>(site: __il::Gc<crate::System::Runtime::CompilerServices::CallSite_1<T>>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> T;
            inst fn CacheTarget<T>(target: T);
            inst fn GetRuleCache<T>() -> __il::Gc<crate::System::Runtime::CompilerServices::RuleCache_1<T>>;
            ctor fn New();
            static fn Stitch<T>(binding: __il::Gc<crate::System::Linq::Expressions::Expression>, signature: __il::Gc<crate::System::Runtime::CompilerServices::CallSiteBinder_LambdaSignature_1<T>>) -> __il::Gc<crate::System::Linq::Expressions::Expression_1<T>>;
            inst fn _ctor() = ".ctor";
            static fn get_UpdateLabel() -> __il::Gc<crate::System::Linq::Expressions::LabelTarget>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+CallSiteBinder+LambdaSignature_1")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "CallSiteBinder/LambdaSignature`1", feature = "System+Runtime+CompilerServices+CallSiteBinder+LambdaSignature_1")]
    class CallSiteBinder_LambdaSignature_1<T>: __il::Il2CppObject {
        fields {
            pub Parameters: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>,
            pub ReturnLabel: __il::Gc<crate::System::Linq::Expressions::LabelTarget>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_Instance() -> __il::Gc<crate::System::Runtime::CompilerServices::CallSiteBinder_LambdaSignature_1<T>>;
        }
    }
}
