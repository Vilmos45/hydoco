use full_moon::ast::Ast;

pub fn parse_lua(source: &std::path::Path) -> Result<Ast, String> {
    full_moon::parse(&source.to_string_lossy().to_owned())
        .map_err(|errors| {
            errors.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n")
        })
}

