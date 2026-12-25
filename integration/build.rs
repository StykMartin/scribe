fn main() {
    embed_resource::compile_for("fake-game.rc", ["fake-game"], embed_resource::NONE)
        .manifest_required()
        .expect("fake-game.rc compiles");
}
