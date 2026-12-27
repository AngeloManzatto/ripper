//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::super::ExecutableSystem;

//-----------------------------------------------------
// Test error
//-----------------------------------------------------

#[derive(Debug, PartialEq, Eq)]
enum TestError {
    Failed,
}

//-----------------------------------------------------
// Test system
//-----------------------------------------------------

struct AppendValue(i32);

impl ExecutableSystem<Vec<i32>, TestError> for AppendValue {
    fn execute(
        &self,
        context: &mut Vec<i32>,
    ) -> Result<(), TestError> {
        context.push(self.0);

        Ok(())
    }
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn struct_can_implement_executable_system() {
    let system = AppendValue(42);

    let mut context = Vec::new();

    system.execute(&mut context).unwrap();

    assert_eq!(context, vec![42]);
}

#[test]
fn closure_can_implement_executable_system() {
    let system = |
        context: &mut Vec<i32>,
    | -> Result<(), TestError> {
        context.push(10);

        Ok(())
    };

    let mut context = Vec::new();

    system.execute(&mut context).unwrap();

    assert_eq!(context, vec![10]);
}

#[test]
fn different_system_implementations_share_contract() {
    let systems: Vec<
        Box<dyn ExecutableSystem<Vec<i32>, TestError>>,
    > = vec![
        Box::new(AppendValue(1)),

        Box::new(
            |context: &mut Vec<i32>| {
                context.push(2);

                Ok(())
            },
        ),
    ];

    let mut context = Vec::new();

    for system in systems {
        system.execute(&mut context).unwrap();
    }

    assert_eq!(context, vec![1, 2]);
}

#[test]
fn executable_system_preserves_execution_error() {
    let system = |
        _context: &mut Vec<i32>,
    | -> Result<(), TestError> {
        Err(TestError::Failed)
    };

    let mut context = Vec::new();

    let result = system.execute(&mut context);

    assert_eq!(result, Err(TestError::Failed));
}