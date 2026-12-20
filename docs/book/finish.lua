-- After Quarto: the book's fonts, and what lets it work when it is opened from a file. A
-- browser refuses there both a script loaded as a module and the search's request for its
-- index, and Quarto forgets there, from page to page, whether the reader chose the dark. Each
-- replacement must find its text, so that another Quarto fails here, aloud.

local out = os.getenv("QUARTO_PROJECT_OUTPUT_DIR")
local fonts = assert(os.getenv("BOOK_FONTS"), "BOOK_FONTS is not set: enter `nix develop .#book`")

local function read(path)
  local file = assert(io.open(path, "rb"))
  local content = file:read("a")
  file:close()
  return content
end

-- What Quarto copied from the Nix store is read-only, so a file is replaced, not opened.
local function write(path, content)
  os.remove(path)
  local file = assert(io.open(path, "wb"))
  file:write(content)
  assert(file:close())
end

local function edit(path, changes)
  local content = read(path)
  for _, change in ipairs(changes) do
    local first, last = content:find(change[1], 1, true)
    assert(first, path .. " has no " .. change[1])
    content = content:sub(1, first - 1) .. change[2] .. content:sub(last + 1)
  end
  write(path, content)
end

pandoc.system.make_directory(out .. "/fonts", true)
for _, font in ipairs(pandoc.system.list_directory(fonts)) do
  write(out .. "/fonts/" .. font, read(fonts .. "/" .. font))
end

local libs = out .. "/site_libs/"
edit(libs .. "quarto-html/quarto.js", {
  { 'import * as tabsets from "./tabsets/tabsets.js";', "" },
  { "tabsets.init();", "" },
})
edit(libs .. "quarto-search/quarto-search.js", {
  { 'window.location.protocol === "file:"', "false" },
  { 'await fetch(offsetURL("search.json"))', "{ status: 200, json: async () => window.bookIndex }" },
})
write(libs .. "quarto-search/index.js", "window.bookIndex = " .. read(out .. "/search.json") .. ";\n")

-- The pages of a folder, and of those below it, `root` being the way back to the book's.
local function pages(folder, root)
  for _, name in ipairs(pandoc.system.list_directory(folder)) do
    local path = folder .. "/" .. name
    if name:match("%.html$") then
      local libs = root .. "site_libs/"
      edit(path, {
        { '<script src="' .. libs .. 'quarto-html/quarto.js" type="module"></script>',
          '<script src="' .. libs .. 'quarto-html/quarto.js" defer></script>' },
        { '<script src="' .. libs .. 'quarto-html/tabsets/tabsets.js" type="module"></script>',
          '<script src="' .. libs .. 'quarto-search/index.js" defer></script>' },
        { "return window.location.protocol === 'file:';", "return false;" },
      })
      write(path, (read(path):gsub('url%("fonts/', 'url("' .. root .. "fonts/")))
    elseif not name:match("%.") and name ~= "site_libs" and name ~= "fonts" then
      pages(path, root .. "../")
    end
  end
end
pages(out, "")
