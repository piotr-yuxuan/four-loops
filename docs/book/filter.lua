-- What the four books, the documentation and the three of the research record, add to their pages, whose Markdown
-- stays as it is: sources in notes, figures drawn inline, the time that a chapter takes, and
-- links that hold from `_book/`.

-- From the top down, so that a table can keep its cells from what is done to the prose.
traverse = "topdown"

local html = quarto.doc.is_format("html:js")

local grades = {
  study = true, preprint = true, report = true, documented = true,
  opinion = true, record = true, run = true, inference = true,
}

local function text(inline)
  return inline and inline.t == "Str" and inline.text or ""
end

local function blank(inline)
  return inline and (inline.t == "Space" or inline.t == "SoftBreak")
end

-- Whether an inline is a link to a source. Every link of a book of the record is one. In the
-- documentation, a link to another page leads the reader on, and stays in its sentence.
local record = quarto.project.directory:match("/research/[%w-]+$")
local function source(inline)
  return inline.t == "Link" and (record or inline.target:match("^https?:"))
end

-- The parenthesis that opens at `first`, if it holds a source: what it holds, the punctuation
-- after it, and where it ends.
local function parenthesis(inlines, first)
  local opening = text(inlines[first]):match("^%(([^()]*)$")
  if not opening then return nil end
  local held, depth, link = pandoc.List({ pandoc.Str(opening) }), 1, false
  for at = first + 1, #inlines do
    link = link or source(inlines[at])
    for place, sign in text(inlines[at]):gmatch("()([()])") do
      depth = depth + (sign == "(" and 1 or -1)
      if depth == 0 then
        held:insert(pandoc.Str(inlines[at].text:sub(1, place - 1)))
        return link and { held = held, after = inlines[at].text:sub(place + 1), last = at }
      end
    end
    held:insert(inlines[at])
  end
  return nil
end

-- The grade of evidence that opens at `first`, such as `[record, 6 December 2026]`, without
-- its brackets: its word as a label, what qualifies it, the punctuation after it, its end.
local function grade(inlines, first)
  if not grades[text(inlines[first]):match("^%[(%l+)")] then return nil end
  local words = ""
  for at = first, #inlines do
    local word, after = text(inlines[at]):match("^(.-)%](.*)$")
    words = words .. (word or pandoc.utils.stringify(inlines[at]))
    if word then
      local name, rest = words:match("^%[(%l+)[,;]?(.*)$")
      if rest:match("^ %d+ %a+ %d+$") then rest = " " .. rest:sub(2):gsub(" ", "\u{a0}") end
      return { held = { pandoc.Span(name, { class = "grade " .. name }), pandoc.Str(rest) },
        after = after, last = at }
    end
  end
  return nil
end

-- A note: in the page, beside the line that cites it where the margin has room, else opened in
-- place by its number, without a script (the theme draws both); in an e-book, a footnote.
local notes = 0
local function note(held)
  if not html then return { pandoc.Note({ pandoc.Para(held) }) } end
  notes = notes + 1
  local id = "note-" .. notes
  return {
    -- A word joiner keeps the number on the line of the word before it.
    pandoc.RawInline("html", '&#8288;<label class="note-number" for="' .. id .. '"></label>'
      .. '<input class="note-switch" type="checkbox" id="' .. id .. '" aria-label="Source">'),
    pandoc.Span(held, { class = "note" }),
  }
end

-- A parenthesis with a link at `first`, and the grade that may follow it, as one.
local function citation(inlines, first)
  local cited = parenthesis(inlines, first)
  if not cited or cited.after ~= "" then return cited end
  local next = cited.last + 1
  local graded = grade(inlines, blank(inlines[next]) and next + 1 or next)
  if not graded then return cited end
  cited.held:insert(pandoc.Space())
  cited.held:extend(graded.held)
  return { held = cited.held, after = graded.after, last = graded.last }
end

-- "... with code review ([the pull request](...)) [report]." becomes "... with code review."
-- and a note that holds the link and its grade.
local function cite(inlines)
  local out, at = pandoc.List(), 1
  while at <= #inlines do
    local cited = citation(inlines, at)
    if cited then
      if blank(out[#out]) then out:remove() end
      out:insert(pandoc.Str(cited.after))
      out:extend(note(cited.held))
      at = cited.last + 1
    else
      out:insert(inlines[at])
      at = at + 1
    end
  end
  return out
end

-- A grade that has no link beside it. In prose it follows its sentence, without a number, and
-- the theme puts it in the margin where there is room; elsewhere it stays where it stands.
local function label(inlines, prose)
  local out, at = pandoc.List(), 1
  while at <= #inlines do
    local graded = grade(inlines, at)
    if graded and prose then
      if blank(out[#out]) then out:remove() end
      out:extend({ pandoc.Str(graded.after), pandoc.Space(),
        pandoc.Span(graded.held, { class = "label" }) })
    elseif graded then
      out:extend(graded.held)
      out:insert(pandoc.Str(graded.after))
    else
      out:insert(inlines[at])
    end
    at = (graded and graded.last or at) + 1
  end
  return out
end

function Inlines(inlines)
  return label(cite(inlines), html)
end

-- The books, which lead to each other, and the pages of each, as its settings list them.
local docs = quarto.project.directory:gsub("/research/[%w-]+$", "")
local books = {}
for _, folder in ipairs({ docs, docs .. "/research/monograph", docs .. "/research/making-it-yours",
  docs .. "/research/where-it-stands" }) do
  local settings = assert(io.open(folder .. "/_quarto.yml"))
  books[folder] = {}
  for page in settings:read("a"):gmatch("%- ([%w/-]+)%.md\n") do books[folder][page .. ".md"] = true end
  settings:close()
end

-- Where a file is once the books are made: a page of a book is in its `_book/`.
local function made(file)
  for folder, pages in pairs(books) do
    local page = pandoc.path.make_relative(file, folder)
    if pages[page] then return folder .. "/_book/" .. page:gsub("%.md$", ".html") end
  end
  return file
end

-- Quarto follows a link between two pages of one book. Any other link to a file is taken from
-- where the page will be. An e-book leaves its files behind, and there only a link to a heading
-- of a chapter is followed: any other link to a file is only its words.
function Link(link)
  if link.target:match("^%l+:") or link.target:sub(1, 1) == "#" then return nil end
  if not html then return link.target:match("^[%w-]+%.md#") and link or link.content end
  local book = quarto.project.directory
  local page = pandoc.path.make_relative(quarto.doc.input_file, book)
  local path, anchor = link.target:match("^([^#]*)(.*)$")
  local from = pandoc.path.directory(page)
  local file = pandoc.path.normalize(pandoc.path.join({ book, from, path }))
  while file:match("/[^/]+/%.%./") do file = file:gsub("/[^/]+/%.%./", "/", 1) end
  if books[book][pandoc.path.make_relative(file, book)] then return nil end
  local there = pandoc.path.normalize(book .. "/_book/" .. from)
  link.target = pandoc.path.make_relative(made(file), there, true) .. anchor
  link.classes:insert("record")
  return link
end

-- A source that opens a paragraph belongs to the table or the quotation above it: it stays
-- there, as a line of its own, and the paragraph goes on without it.
function Para(para)
  local cited = citation(para.content, 1)
  if not cited then return nil end
  local rest = pandoc.List({ table.unpack(para.content, cited.last + 1) })
  if blank(rest[1]) then rest:remove(1) end
  local blocks = { pandoc.Div({ pandoc.Para(cited.held) }, { class = "source" }) }
  if #rest > 0 then table.insert(blocks, pandoc.Para(rest)) end
  return blocks
end

-- In a cell, the name of a source is part of what the table says: it stays there. Columns of
-- equal widths were given them by nobody: each takes the room that its content needs.
function Table(element)
  for _, column in ipairs(element.colspecs) do column[2] = nil end
  local cells = element:walk({
    Inlines = function(inlines) return label(inlines, false) end,
    Link = Link,
  })
  return pandoc.Div({ cells }, { class = "wide-table" }), false
end

-- Code too wide for the column, though not for the column and the margin, may take both.
function CodeBlock(block)
  local widest = 0
  for line in block.text:gmatch("[^\n]+") do widest = math.max(widest, #line) end
  if widest < 74 or widest > 110 then return nil end
  block.classes:insert("wide")
  return block
end

-- A figure is drawn inline, so that it follows the theme.
function Figure(figure)
  local image = figure.content[1].content[1]
  if not html then return nil end
  local file = assert(io.open(pandoc.path.directory(quarto.doc.input_file) .. "/" .. image.src))
  local svg = file:read("a")
  file:close()
  local caption = pandoc.write(pandoc.Pandoc({ pandoc.Plain(image.caption) }), "html")
  return pandoc.RawBlock("html", '<figure class="drawing"><div>' .. svg .. "</div><figcaption>"
    .. caption .. "</figcaption></figure>")
end

-- The minutes that a chapter takes, at 230 words a minute, at its head.
function Pandoc(doc)
  local file = pandoc.path.filename(quarto.doc.input_file)
  if file:match("^answers") then
    return doc:walk({ Header = function(header)
      if header.level == 3 then header.classes:insert("question") end
      return header
    end })
  end
  if not html or not file:match("^%d%d%-") then return nil end
  local words = 0
  for word in pandoc.utils.stringify(doc.blocks):gmatch("%S+") do
    if word:find("%w") then words = words + 1 end
  end
  -- The tool's name stays whole in a title, with a hyphen that does not break.
  doc.meta.title = pandoc.Inlines(doc.meta.title):walk({ Str = function(word)
    return pandoc.Str((word.text:gsub("four%-loops", "four\u{2011}loops")))
  end })
  doc.meta.subtitle = math.ceil(words / 230) .. " minutes to read"
  return doc
end
