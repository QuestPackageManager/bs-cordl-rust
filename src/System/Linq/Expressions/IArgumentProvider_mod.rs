use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+IArgumentProvider")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "IArgumentProvider", feature = "System+Linq+Expressions+IArgumentProvider")]
    interface IArgumentProvider, contract = IArgumentProvider_Methods {
        methods {
            virtual(0) fn GetArgument(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(1) fn get_ArgumentCount() -> i32;
        }
    }
}
