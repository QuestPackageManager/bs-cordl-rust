use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+TryExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "TryExpression", feature = "System+Linq+Expressions+TryExpression")]
    class TryExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
            pub _Body_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _Handlers_k__BackingField: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::CatchBlock>>>,
            pub _Finally_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _Fault_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
        }
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, body: __il::Gc<crate::System::Linq::Expressions::Expression>, finally: __il::Gc<crate::System::Linq::Expressions::Expression>, fault: __il::Gc<crate::System::Linq::Expressions::Expression>, handlers: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::CatchBlock>>>);
            inst fn Update(body: __il::Gc<crate::System::Linq::Expressions::Expression>, handlers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::Expressions::CatchBlock>>>, finally: __il::Gc<crate::System::Linq::Expressions::Expression>, fault: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::TryExpression>;
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, body: __il::Gc<crate::System::Linq::Expressions::Expression>, finally: __il::Gc<crate::System::Linq::Expressions::Expression>, fault: __il::Gc<crate::System::Linq::Expressions::Expression>, handlers: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::CatchBlock>>>) = ".ctor";
            inst fn get_Body() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_Fault() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_Finally() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_Handlers() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::CatchBlock>>>;
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
