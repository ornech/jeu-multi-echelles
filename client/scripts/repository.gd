class_name Repository
extends RefCounted
## Where the client finds the files it reads beside its project: the catalogues and textures of
## the repository, and the agent. A release keeps them at the same places, around the folder of
## its executable, which stands for the Godot project.

## The name of the agent beside the executable of a release.
const AGENT := "agent"


## The folder of the repository, the parent of the Godot project.
static func root() -> String:
	if OS.has_feature("template"):
		return OS.get_executable_path().get_base_dir().get_base_dir()
	return ProjectSettings.globalize_path("res://").trim_suffix("/").get_base_dir()


## The agent the connection form offers: the build of the repository, or that of the release.
static func agent() -> String:
	if OS.has_feature("template"):
		return OS.get_executable_path().get_base_dir().path_join(AGENT)
	return root().path_join("target/debug/client")


## Where the connection form keeps its choice: beside the project, each copy of the repository
## its own, or for a release, whose project cannot be written, in the folder of the user.
static func connection_config() -> String:
	if OS.has_feature("template"):
		return "user://connection.cfg"
	return "res://connection.local.cfg"
