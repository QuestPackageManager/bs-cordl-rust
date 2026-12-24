use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+IDynamicMetaObjectProvider")]
cordl_type! {
    #[il2cpp("System.Dynamic", "IDynamicMetaObjectProvider", feature = "System+Dynamic+IDynamicMetaObjectProvider")]
    interface IDynamicMetaObjectProvider, contract = IDynamicMetaObjectProvider_Methods {
        methods {
            virtual(0) fn GetMetaObject(parameter: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
        }
    }
}
