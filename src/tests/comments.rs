// Test to verify that comments are actually being generated and validated

use crate::*;
use swc_core::ecma::transforms::testing::Tester;
use swc_core::ecma::visit::fold_pass;

#[test]
fn verify_i18n_comments_are_generated() {
    Tester::run(|tester| {
        let input = r#"
            import { defineMessage } from '@lingui/macro';
            const message = defineMessage`Hello world`;
        "#;

        let syntax = swc_core::ecma::parser::Syntax::Typescript(swc_core::ecma::parser::TsSyntax {
            tsx: true,
            ..Default::default()
        });

        let pass = fold_pass(tests::common::WithComments {
            inner: LinguiMacroFolder::default(),
            comments: tester.comments.clone(),
        });

        let actual_program = tester
            .apply_transform(pass, "input.js", syntax, Some(true), input)
            .unwrap();

        // Print with comments to verify they exist
        let comments = tester.comments.clone();
        let output = tester.print(&actual_program, &comments);

        // Verify the output contains the i18n comment
        assert!(
            output.contains("/*i18n*/"),
            "Output should contain /*i18n*/ comment but got:\n{}",
            output
        );

        // Verify it's in the right place (before the object literal)
        assert!(
            output.contains("/*i18n*/ {"),
            "Comment should be directly before the object literal but got:\n{}",
            output
        );

        Ok(())
    });
}

#[test]
fn verify_production_mode_omits_comments() {
    Tester::run(|tester| {
        let input = r#"
            import { defineMessage } from '@lingui/macro';
            const message = defineMessage`Hello world`;
        "#;

        let syntax = swc_core::ecma::parser::Syntax::Typescript(swc_core::ecma::parser::TsSyntax {
            tsx: true,
            ..Default::default()
        });

        let pass = fold_pass(tests::common::WithComments {
            inner: LinguiMacroFolder::new(LinguiOptions {
                strip_non_essential_fields: true,
                ..Default::default()
            }),
            comments: tester.comments.clone(),
        });

        let actual_program = tester
            .apply_transform(pass, "input.js", syntax, Some(true), input)
            .unwrap();

        // Print with comments
        let comments = tester.comments.clone();
        let output = tester.print(&actual_program, &comments);

        // Verify the output does NOT contain the i18n comment in production mode
        assert!(
            !output.contains("/*i18n*/"),
            "Production mode should NOT contain /*i18n*/ comment but got:\n{}",
            output
        );

        Ok(())
    });
}
