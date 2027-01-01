// Build script for the C solutions.
//
// Run everything from the repository root; all paths here are relative to it. Bootstrap
// once, then run `build/nob`. nob rebuilds itself whenever nob.c or nob.h change.
//   Linux, macOS:  cc c/nob.c -o build/nob
//   Windows:       cl /nologo c\nob.c /Fe:build\nob.exe /Fo:build\nob.obj
//                  (from a developer shell, so cl.exe is on PATH)
//
// The compiler that built nob picks the toolchain: MSVC if nob was built with cl.exe,
// otherwise `cc` with GCC/Clang flags. nob.h makes the same choice when it rebuilds
// itself. The flags below are the GCC/Clang ones; see compile_cmd() for their MSVC
// counterparts.
//
// Every run:
//   1. Writes compile_commands.json in the repository root, for clangd.
//   2. Builds the unit tests (unit_tests.c) and runs them.
//   3. Only if they pass, builds the solutions binary.
// Everything is built with the same flags, with -O3 and link time optimization.
//
// Flags worth knowing about:
//   -flto                    Link time optimization, passed to both compile and link. The
//                            compiler then optimizes across .c files at link time, so
//                            small util.c functions (queue, array helpers) can be inlined
//                            into the solutions. -O3 is repeated on the link line because
//                            that is where the cross-file code generation happens. The
//                            link uses -flto=auto so GCC compiles its link time
//                            partitions in parallel; that only affects build time, not
//                            the output. Clang treats it the same as plain -flto.
//   -Wno-stringop-overflow   Link only. With LTO, GCC inlines _str_remove_impl and
//                            _arr_remove_impl into unit tests that pass out-of-range
//                            indices, and warns about a memmove of size (size_t)-10 on a
//                            path the bounds checks already rule out. A false positive;
//                            the per-file compiles still keep the warning.
//   -DNDEBUG                 Compile only. Turns every assert() into a no-op, in both
//                            binaries, so asserts cost nothing in hot paths (-O3 alone
//                            does not do this). REQUIRE is unaffected and always checks.
//   -isystem c/deps          Compile only. Third-party headers, included by their path in
//                            that folder: #include <simde/x86/sse2.h>. -isystem rather
//                            than -I silences warnings from inside them. Changes to
//                            these headers don't trigger a rebuild.
//   -mpopcnt                 Compile only, x86-64 only. Lets the popcount builtins use the
//                            popcnt instruction; without it GCC calls a slow library
//                            function. ARM compilers reject the flag and don't need it.
//
// Sources in c/src/:
//   unit_tests.c                Only in the test runner.
//   main.c, year folders        Only in the solutions binary.
//   Other top-level .c files    In both.
//
// Outputs, relative to the repository root:
//   build/release/aoc_c           The solutions binary (next to the Rust one).
//   build/release/_run_tests      The test runner.
//   build/c/...                   Object files, mirroring c/src/.
//   compile_commands.json         For clangd.
#define SELF "c/nob.c"
#define SRC_DIR "c/src"
#define DEPS_DIR "c/deps"
#define BUILD_DIR "build"

// nob.h's own MSVC rebuild command has no /Fo, so cl.exe drops nob.obj into the current
// directory, the repository root. Put it in BUILD_DIR instead. The trailing slash makes
// /Fo a directory, so the object is named after the source: build/nob.obj.
#if defined(_MSC_VER) && !defined(__clang__)
#define NOB_REBUILD_URSELF(binary_path, source_path)              \
  "cl.exe", "/nologo", nob_temp_sprintf("/Fe:%s", (binary_path)), \
    nob_temp_sprintf("/Fo:%s/", BUILD_DIR), source_path
#endif

#define NOB_IMPLEMENTATION
#include "nob.h"

#define OBJ_DIR BUILD_DIR "/c"
#define JOBS 8

// Clang targeting Windows also defines _MSC_VER, but nob.h rebuilds itself with clang
// then, so only real MSVC counts.
#if defined(_MSC_VER) && !defined(__clang__)
#define USE_MSVC 1
#define OBJ_EXT ".obj"
#else
#define USE_MSVC 0
#define OBJ_EXT ".o"
#endif

// Without the suffix nob_needs_rebuild() would look for a file that never exists, and
// relink every run.
#ifdef _WIN32
#define EXE_EXT ".exe"
#else
#define EXE_EXT ""
#endif

typedef struct
{
  const char **items;
  size_t       count;
  size_t       capacity;
} Paths;

typedef struct
{
  const char *name;  // Shown in logs.
  const char *binary;
  Paths       srcs;
} Target;

typedef struct
{
  Target *aoc;
  Target *tests;
  Paths  *headers;  // Every .h file under SRC_DIR.
} Walk;

static bool collect_sources(Nob_Walk_Entry entry)
{
  Walk *walk = entry.data;
  // nob_walk_dir() joins paths with '\' on Windows. Switch to '/' so the checks below and
  // every command see one kind of path; Windows tools accept both.
  char *src = nob_temp_strdup(entry.path);
  for (char *p = src; *p; ++p)
    if (*p == '\\')
      *p = '/';
  // src is SRC_DIR or starts with "SRC_DIR/".
  const char *rel = src + strlen(SRC_DIR);
  if (*rel == '/')
    ++rel;
  if (entry.type == NOB_FILE_DIRECTORY) {
    // Mirror the source tree for the object files. Parents are visited before children.
    return nob_mkdir_if_not_exists(nob_temp_sprintf("%s/%s", OBJ_DIR, rel));
  }
  if (entry.type != NOB_FILE_REGULAR) {
    // nob_get_file_type() reports a file it can't stat as an invalid type.
    return entry.type == NOB_FILE_SYMLINK || entry.type == NOB_FILE_OTHER;
  }
  Nob_String_View path = nob_sv_from_cstr(src);
  if (nob_sv_end_with(path, ".h")) {
    nob_da_append(walk->headers, src);
  }
  else if (nob_sv_end_with(path, ".c")) {
    bool const is_test = strcmp(rel, "unit_tests.c") == 0;
    bool const is_main = strcmp(rel, "main.c") == 0 || strchr(rel, '/') != NULL;
    if (!is_test)
      nob_da_append(&walk->aoc->srcs, src);
    if (!is_main)
      nob_da_append(&walk->tests->srcs, src);
  }
  return true;
}

static const char *obj_path(const char *src)
{
  const char *rel = src + strlen(SRC_DIR "/");
  return nob_temp_sprintf("%s/%.*s" OBJ_EXT, OBJ_DIR, (int)(strlen(rel) - 2), rel);
}

// The one place a compile command is put together. Both the build and
// compile_commands.json use it, so they cannot disagree.
static void compile_cmd(Nob_Cmd *cmd, const char *src)
{
#if USE_MSVC
  // /O2                       MSVC has no -O3; /O2 is its highest level.
  // /GL                       Whole program optimization, the -flto counterpart. Needs
  //                           /LTCG on the link line.
  // /W4                       Closest to -Wall -Wextra. MSVC's /Wall is far noisier.
  // /D_CRT_SECURE_NO_WARNINGS Silences the "use fopen_s instead" deprecation warnings
  //                           for standard C functions.
  // /wd4127 /wd4130           Off: "conditional expression is constant" and "logical
  //                           operation on address of string constant". They fire on
  //                           do { } while (0) and assert(x && "message"), which GCC and
  //                           Clang accept silently, and bury every other warning.
  // /utf-8                    Read the sources as UTF-8 and keep string literals UTF-8.
  //                           Without it, a source file with no BOM is read in the
  //                           system's ANSI code page, which can mangle "µs".
  // /external:I, /external:W0 The -isystem counterpart. Needs Visual Studio 2019 16.10.
  // /std:c11 also turns on the conforming preprocessor.
  nob_cmd_append(cmd,
                 "cl.exe",
                 "/nologo",
                 "/utf-8",
                 "/std:c11",
                 "/W4",
                 "/wd4127",
                 "/wd4130",
                 "/O2",
                 "/GL",
                 "/DNDEBUG",
                 "/D_CRT_SECURE_NO_WARNINGS",
                 "/I",
                 SRC_DIR,
                 "/external:W0",
                 "/external:I",
                 DEPS_DIR);
  nob_cmd_append(cmd, "/c", src, nob_temp_sprintf("/Fo:%s", obj_path(src)));
#else
  nob_cmd_append(cmd,
                 "cc",
                 "-std=c11",
                 "-Wall",
                 "-Wextra",
                 "-O3",
                 "-flto",
                 "-DNDEBUG",
                 "-I",
                 SRC_DIR,
                 "-isystem",
                 DEPS_DIR);
#if defined(__x86_64__)
  nob_cmd_append(cmd, "-mpopcnt");
#endif
  nob_cmd_append(cmd, "-c", src, "-o", obj_path(src));
#endif
}

static void json_string(Nob_String_Builder *sb, const char *s)
{
  nob_da_append(sb, '"');
  for (; *s; ++s) {
    if (*s == '"' || *s == '\\')
      nob_da_append(sb, '\\');
    nob_da_append(sb, *s);
  }
  nob_da_append(sb, '"');
}

static void json_entry(Nob_String_Builder *sb,
                       const char         *dir,
                       const char         *file,
                       Nob_Cmd             cmd)
{
  nob_sb_append_cstr(sb, sb->count > 2 ? ",\n  {" : "  {");
  nob_sb_append_cstr(sb, "\"directory\": ");
  json_string(sb, dir);
  nob_sb_append_cstr(sb, ", \"file\": ");
  json_string(sb, file);
  nob_sb_append_cstr(sb, ", \"arguments\": [");
  for (size_t i = 0; i < cmd.count; ++i) {
    if (i > 0)
      nob_sb_append_cstr(sb, ", ");
    json_string(sb, cmd.items[i]);
  }
  nob_sb_append_cstr(sb, "]}");
}

static bool contains(Paths const *paths, const char *path)
{
  for (size_t i = 0; i < paths->count; ++i)
    if (strcmp(paths->items[i], path) == 0)
      return true;
  return false;
}

// Written before building anything, so clangd keeps working even when the tests fail and
// the solutions binary is never built. One entry per source file. `self` is the command
// nob rebuilds itself with.
static bool write_compile_commands(Target const *aoc, Target const *tests, Nob_Cmd self)
{
  const char        *cwd  = nob_get_current_dir_temp();
  Nob_String_Builder json = {0};
  Nob_Cmd            cmd  = {0};
  nob_sb_append_cstr(&json, "[\n");
  // An entry for this build script, so clangd works in nob.c too.
  json_entry(&json, cwd, SELF, self);
  for (size_t i = 0; i < aoc->srcs.count; ++i) {
    cmd.count = 0;
    compile_cmd(&cmd, aoc->srcs.items[i]);
    json_entry(&json, cwd, aoc->srcs.items[i], cmd);
  }
  for (size_t i = 0; i < tests->srcs.count; ++i) {
    if (contains(&aoc->srcs, tests->srcs.items[i]))
      continue;
    cmd.count = 0;
    compile_cmd(&cmd, tests->srcs.items[i]);
    json_entry(&json, cwd, tests->srcs.items[i], cmd);
  }
  nob_sb_append_cstr(&json, "\n]\n");
  bool const ok = nob_write_entire_file("compile_commands.json", json.items, json.count);
  nob_sb_free(json);
  nob_cmd_free(cmd);
  return ok;
}

// Compiles the out-of-date sources of `t` in parallel, then links it if needed.
static bool build(Target const *t, Paths const *headers)
{
  nob_log(NOB_INFO, "Building %s", t->name);
  Nob_Cmd   cmd   = {0};
  Nob_Procs procs = {0};
  Paths     deps  = {0};
  Paths     objs  = {0};
  for (size_t i = 0; i < t->srcs.count; ++i) {
    const char *src = t->srcs.items[i];
    const char *obj = obj_path(src);
    nob_da_append(&objs, obj);
    // An object is out of date if its source, any header, or this build script changed.
    // Changing flags means editing nob.c, so that rebuilds everything.
    deps.count = 0;
    nob_da_append(&deps, src);
    nob_da_append(&deps, SELF);
    nob_da_append_many(&deps, headers->items, headers->count);
    int const stale = nob_needs_rebuild(obj, deps.items, deps.count);
    if (stale < 0)
      return false;
    if (stale) {
      compile_cmd(&cmd, src);
      if (!nob_cmd_run(&cmd, .async = &procs, .max_procs = JOBS))
        return false;
    }
  }
  if (!nob_procs_flush(&procs))
    return false;
  int const relink = nob_needs_rebuild(t->binary, objs.items, objs.count);
  if (relink < 0)
    return false;
  if (relink) {
#if USE_MSVC
    // Linking through cl.exe rather than link.exe, so the linker next to cl.exe is used
    // and not some other `link` on PATH (Git Bash has one). /LTCG finishes the /GL code
    // generation; the math functions are in the C runtime, so there is no -lm.
    nob_cmd_append(&cmd, "cl.exe", "/nologo", nob_temp_sprintf("/Fe:%s", t->binary));
    nob_da_append_many(&cmd, objs.items, objs.count);
    nob_cmd_append(&cmd, "/link", "/LTCG");
#else
    // See the top of this file for -flto and -Wno-stringop-overflow.
    nob_cmd_append(
      &cmd, "cc", "-O3", "-flto=auto", "-Wno-stringop-overflow", "-o", t->binary);
    nob_da_append_many(&cmd, objs.items, objs.count);
    nob_cmd_append(&cmd, "-lm");
#endif
    if (!nob_cmd_run(&cmd))
      return false;
  }
  return true;
}

int main(int argc, char **argv)
{
  NOB_GO_REBUILD_URSELF(argc, argv);

  // The command nob rebuilds itself with, for compile_commands.json.
  Nob_Cmd self = {0};
  nob_cmd_append(&self, NOB_REBUILD_URSELF(argv[0], SELF));

  Target aoc   = {.name = "solutions", .binary = BUILD_DIR "/release/aoc_c" EXE_EXT};
  Target tests = {.name   = "unit tests",
                  .binary = BUILD_DIR "/release/_run_tests" EXE_EXT};
  if (!nob_mkdir_if_not_exists(BUILD_DIR) || !nob_mkdir_if_not_exists(OBJ_DIR) ||
      !nob_mkdir_if_not_exists(BUILD_DIR "/release"))
    return 1;

  if (nob_get_file_type(SRC_DIR) != NOB_FILE_DIRECTORY) {
    nob_log(
      NOB_ERROR, "%s is not a directory. Run nob from the repository root.", SRC_DIR);
    return 1;
  }
  Paths headers = {0};
  Walk  walk    = {.aoc = &aoc, .tests = &tests, .headers = &headers};
  if (!nob_walk_dir(SRC_DIR, collect_sources, .data = &walk))
    return 1;
  if (aoc.srcs.count == 0 || tests.srcs.count == 0) {
    nob_log(
      NOB_ERROR, "Found no sources for the solutions or the unit tests in %s/", SRC_DIR);
    return 1;
  }

  if (!write_compile_commands(&aoc, &tests, self))
    return 1;

  // The tests must pass before the solutions are built.
  if (!build(&tests, &headers))
    return 1;
  Nob_Cmd cmd = {0};
  nob_cmd_append(&cmd, tests.binary);
  if (!nob_cmd_run(&cmd)) {
    nob_log(NOB_ERROR, "Unit tests failed. Not building the solutions.");
    return 1;
  }

  if (!build(&aoc, &headers))
    return 1;
  nob_log(NOB_INFO, "Built %s", aoc.binary);
  return 0;
}
