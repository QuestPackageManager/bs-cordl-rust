#[cfg(feature = "cordl_class_System+Threading+Tasks+SystemThreadingTasks_FutureDebugView_1")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct SystemThreadingTasks_FutureDebugView_1<TResult: quest_hook::libil2cpp::Type> {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    __cordl_phantom_TResult: std::marker::PhantomData<TResult>,
}
#[cfg(feature = "cordl_class_System+Threading+Tasks+SystemThreadingTasks_FutureDebugView_1")]
unsafe impl<TResult: quest_hook::libil2cpp::Type> quest_hook::libil2cpp::Type
    for crate::System::Threading::Tasks::SystemThreadingTasks_FutureDebugView_1<TResult>
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.Threading.Tasks";
    const CLASS_NAME: &'static str = "SystemThreadingTasks_FutureDebugView`1";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::Il2CppClass> =
            quest_hook::libil2cpp::GenericCache::new();
        CLASS.get::<Self>(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "System.Threading.Tasks",
                "SystemThreadingTasks_FutureDebugView`1",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "System.Threading.Tasks", "SystemThreadingTasks_FutureDebugView`1"
                )
            })
            .make_generic::<(TResult)>()
            .unwrap_or_else(|e| {
                panic!(
                    "failed to instantiate generic class {}.{}: {e:?}",
                    "System.Threading.Tasks", "SystemThreadingTasks_FutureDebugView`1"
                )
            })
            .unwrap_or_else(|| {
                panic!(
                    "generic class instantiation returned no class for {}.{}",
                    "System.Threading.Tasks", "SystemThreadingTasks_FutureDebugView`1"
                )
            })
        })
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.class()
            .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_argument(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_value_parameter(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
}
#[cfg(feature = "System+Threading+Tasks+SystemThreadingTasks_FutureDebugView_1")]
impl<TResult: quest_hook::libil2cpp::Type> std::ops::Deref
    for crate::System::Threading::Tasks::SystemThreadingTasks_FutureDebugView_1<TResult>
{
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+Threading+Tasks+SystemThreadingTasks_FutureDebugView_1")]
impl<TResult: quest_hook::libil2cpp::Type> std::ops::DerefMut
    for crate::System::Threading::Tasks::SystemThreadingTasks_FutureDebugView_1<TResult>
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+Threading+Tasks+SystemThreadingTasks_FutureDebugView_1")]
impl<TResult: quest_hook::libil2cpp::Type>
    crate::System::Threading::Tasks::SystemThreadingTasks_FutureDebugView_1<TResult>
{
}
#[cfg(feature = "cordl_class_System+Threading+Tasks+SystemThreadingTasks_FutureDebugView_1")]
impl<TResult: quest_hook::libil2cpp::Type> AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Threading::Tasks::SystemThreadingTasks_FutureDebugView_1<TResult>
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+Threading+Tasks+SystemThreadingTasks_FutureDebugView_1")]
impl<TResult: quest_hook::libil2cpp::Type> AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Threading::Tasks::SystemThreadingTasks_FutureDebugView_1<TResult>
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
