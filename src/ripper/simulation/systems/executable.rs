//-----------------------------------------------------
// ExecutableSystem
//-----------------------------------------------------

/// Defines executable simulation behavior operating
/// on a supplied execution context.
///
/// The context determines which information the system
/// may access and which operations it may perform.
pub trait ExecutableSystem<C: ?Sized, E> {
    /// Executes the system within the supplied context.
    fn execute(
        &self,
        context: &mut C,
    ) -> Result<(), E>;
}

//-----------------------------------------------------
// Function-based executable systems
//-----------------------------------------------------

/// Allows compatible functions and closures to be
/// used as executable systems.
impl<C: ?Sized, E, F> ExecutableSystem<C, E> for F
where
    F: Fn(&mut C) -> Result<(), E>,
{
    fn execute(
        &self,
        context: &mut C,
    ) -> Result<(), E> {
        self(context)
    }
}