use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+LabelExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "LabelExpression", feature = "System+Linq+Expressions+LabelExpression")]
    class LabelExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _Target_k__BackingField: __il::Gc<crate::System::Linq::Expressions::LabelTarget>,
            pub _DefaultValue_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
        }
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(label: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, defaultValue: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn Update(target: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, defaultValue: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::LabelExpression>;
            inst fn _ctor(label: __il::Gc<crate::System::Linq::Expressions::LabelTarget>, defaultValue: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
            inst fn get_DefaultValue() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            inst fn get_Target() -> __il::Gc<crate::System::Linq::Expressions::LabelTarget>;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
