use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+CatchBlock")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "CatchBlock", feature = "System+Linq+Expressions+CatchBlock")]
    class CatchBlock: __il::Il2CppObject {
        fields {
            pub _Variable_k__BackingField: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>,
            pub _Test_k__BackingField: __il::Gc<crate::System::Type>,
            pub _Body_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _Filter_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
        }
        methods {
            ctor fn New(test: __il::Gc<crate::System::Type>, variable: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>, body: __il::Gc<crate::System::Linq::Expressions::Expression>, filter: __il::Gc<crate::System::Linq::Expressions::Expression>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn Update(variable: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>, filter: __il::Gc<crate::System::Linq::Expressions::Expression>, body: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::CatchBlock>;
            inst fn _ctor(test: __il::Gc<crate::System::Type>, variable: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>, body: __il::Gc<crate::System::Linq::Expressions::Expression>, filter: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
            inst fn get_Body() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_Filter() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_Test() -> __il::Gc<crate::System::Type>;
            inst fn get_Variable() -> __il::Gc<crate::System::Linq::Expressions::ParameterExpression>;
        }
    }
}
