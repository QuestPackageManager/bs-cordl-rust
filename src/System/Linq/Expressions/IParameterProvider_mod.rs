use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+IParameterProvider")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "IParameterProvider", feature = "System+Linq+Expressions+IParameterProvider")]
    interface IParameterProvider, contract = IParameterProvider_Methods {
        methods {
            virtual(0) fn GetParameter(index: i32) -> __il::Gc<crate::System::Linq::Expressions::ParameterExpression>;
            virtual(1) fn get_ParameterCount() -> i32;
        }
    }
}
