//! What is wrong with a manifest, a catalog, a name, a release or the saved state.

phrases! {
    bad_version(text: &str) =>
        "versión no válida: “{text}” (solo x.y.z)",
        "invalid version: “{text}” (only x.y.z)";
    bad_manifest(why: &str) =>
        "no se entiende el fexarium.json: {why}",
        "cannot understand fexarium.json: {why}";
    newer_schema(schema: u64) =>
        "este programa necesita un fexarium más nuevo (schema {schema}); ejecuta fexarium update fexarium",
        "this program needs a newer fexarium (schema {schema}); run fexarium update fexarium";
    bad_field(field: &str, value: &str) =>
        "{field} no válido: “{value}”",
        "invalid {field}: “{value}”";
    quoted_field(field: &str, value: &str) =>
        "{field} “{value}”",
        "{field} “{value}”";
    data_dir_outside(dir: &str) =>
        r"data_dirs fuera de %LOCALAPPDATA%\Fexarium: “{dir}”",
        r"data_dirs outside %LOCALAPPDATA%\Fexarium: “{dir}”";
    bad_catalog(why: &str) =>
        "no se entiende el catálogo: {why}",
        "cannot understand the catalog: {why}";
    bad_target(text: &str) =>
        "“{text}” no es una app: escribe un nombre del catálogo u owner/repo, con @x.y.z si quieres una versión",
        "“{text}” is not an app: write a name of the catalog or owner/repo, with @x.y.z if you want a version";
    unexpected_redirect(repository: &str, location: &str) =>
        "{repository}: GitHub respondió con una dirección inesperada: “{location}”",
        "{repository}: GitHub answered with an unexpected address: “{location}”";
    bad_sha256_file(name: &str) =>
        "el .sha256 publicado no es una línea válida para {name}",
        "the published .sha256 is not a valid line for {name}";
    bad_state(why: &str) =>
        "no se entiende cli\\installed.json ({why}): no se toca nada",
        "cannot understand cli\\installed.json ({why}): nothing is touched";
    old_catalog(why: &str) =>
        "no pude leer el catálogo publicado ({why}); uso el que tengo guardado",
        "could not read the published catalog ({why}); using the saved one";
    not_published(url: &str) =>
        "no está publicado: {url}",
        "not published: {url}";
    not_in_catalog(id: &str) =>
        "no hay ninguna app “{id}” en el catálogo (una nueva tarda hasta 1 h en aparecer); también puedes escribir owner/repo",
        "there is no app “{id}” in the catalog (a new one takes up to 1 h to show up); you can also write owner/repo";
    bad_tag(repository: &str, tag: &str) =>
        "{repository}: la etiqueta “{tag}” no es una v seguida de una versión x.y.z",
        "{repository}: the tag “{tag}” is not a v followed by a version x.y.z";
    no_manifest(repository: &str, tag: &str) =>
        "{repository} no publica fexarium.json en {tag}: no sé instalarlo",
        "{repository} publishes no fexarium.json at {tag}: I cannot install it";
    no_releases(repository: &str) =>
        "{repository} no tiene versiones publicadas",
        "{repository} has no published releases";
    no_repository(repository: &str) =>
        "no existe el repositorio {repository}",
        "the repository {repository} does not exist";
    web_answered(repository: &str, code: u16) =>
        "{repository}: GitHub respondió {code}",
        "{repository}: GitHub answered {code}";
    manifest_disagrees(field: &str, value: &str) =>
        "el fexarium.json publicado no es de esta versión: {field} dice “{value}”",
        "the published fexarium.json is not of this version: {field} says “{value}”";
    wrong_sha256(name: &str) =>
        "el sha256 de {name} no coincide con el publicado: no se instala",
        "the sha256 of {name} does not match the published one: nothing is installed";
    not_a_program(path: &str) =>
        "{path} no es un programa de Windows",
        "{path} is not a Windows program";
    missing_in_zip(path: &str) =>
        "el zip no trae {path}",
        "the zip has no {path}";
    check_failed(code: i32, line: &str, wanted: &str) =>
        "falló la comprobación (código {code}, escribió “{line}”, se esperaba “{wanted}”)",
        "the check failed (code {code}, it wrote “{line}”, expected “{wanted}”)";
}

words! {
    no_windows_target =>
        "no hay versión para windows-x86_64",
        "there is no version for windows-x86_64";
    zip_without_manifest =>
        "el zip no trae fexarium.json",
        "the zip has no fexarium.json";
    zip_manifest_differs =>
        "el fexarium.json del zip no es el de la etiqueta",
        "the fexarium.json of the zip is not the one of the tag";
}
