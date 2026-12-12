/// Re-exports shared data to other modules. Should not depend on any Typst file other than utils.typ.

#import "utils.typ"

#let rawRoles = json("data/roles.json")
#let rawJinxes = json("data/jinxes.json")
#let rawNightsheet = json("data/nightsheet.json")

#let optionsFile = sys.inputs.at("options", default: "options.json")
#let options = json(optionsFile)

// This should be the join of both game & script tool translations
#let translationsFile = sys.inputs.at("translations", default: "translations.json")
#let translations = json(translationsFile)

// Ensure certain keys exist even if they are empty
#{
  if not "roles" in translations {
    translations.insert("roles", (:))
  }

  if not "jinxes" in translations {
    translations.insert("jinxes", (:))
  }

  if not "keyword" in translations {
    translations.insert("keyword", (:))
  }

  if not "print" in translations {
    translations.insert("print", (:))
  }
}


/// Role dictionary with character IDs as keys
#let roles = rawRoles.map(x => (x.at("id"), x)).to-dict()

#let parseJinxes(raw) = raw.map(x => (x.at("id"), x.jinx.map(o => (o.id, o.reason)).to-dict())).to-dict()

/// Jinx dictionary, presented as a nested dictionary
#let jinxes = parseJinxes(rawJinxes)

/// Night order data
#let nightsheet = rawNightsheet

/// Alignment suffixes, for identifying images
#let alignmentSuffix = (
  townsfolk: "_g",
  outsider: "_g",
  minion: "_e",
  demon: "_e",
  traveller: "",
  travellerGood: "_g",
  travellerEvil: "_e",
  fabled: "",
  loric: "",
  special: "",
)

#roles.insert(
  "dusk",
  (
    id: "dusk",
    name: translations.roles.at("dusk", default: (:)).at("name", default: "Dusk"),
    team: "special",
    edition: "special",
    firstNightReminder: translations.roles.at("dusk", default: (:)).at("first", default: "Start the Night Phase."),
    otherNightReminder: translations.roles.at("dusk", default: (:)).at("first", default: "Start the Night Phase."),
  ),
)
#roles.insert(
  "dawn",
  (
    id: "dawn",
    name: translations.roles.at("dawn", default: (:)).at("name", default: "Dawn"),
    team: "special",
    edition: "special",
    firstNightReminder: translations
      .roles
      .at("dusk", default: (:))
      .at("first", default: "Wait for a few seconds. End the Night Phase."),
    otherNightReminder: translations
      .roles
      .at("dusk", default: (:))
      .at("first", default: "Wait for a few seconds. End the Night Phase."),
  ),
)
#roles.insert(
  "minioninfo",
  (
    id: "minioninfo",
    name: translations.roles.at("minioninfo", default: (:)).at("name", default: "Minion Info"),
    team: "special",
    edition: "special",
    firstNightReminder: translations
      .roles
      .at("minioninfo", default: (:))
      .at(
        "first",
        default: "If there are 7 or more players, wake all Minions: Show the *THIS IS THE DEMON* token. Point to the Demon. Show the *THESE ARE YOUR MINIONS* token. Point to the other Minions.",
      ),
  ),
)
#roles.insert("demoninfo", (
  id: "demoninfo",
  name: translations.roles.at("demoninfo", default: (:)).at("name", default: "Demon Info"),
  team: "special",
  edition: "special",
  firstNightReminder: translations.roles.at("demoninfo", default: (:)).at(
    "first",
    default: "If there are 7 or more players, wake the Demon: Show the *THESE ARE YOUR MINIONS* token. Point to all Minions. Show the *THESE CHARACTERS ARE NOT IN PLAY* token. Show 3 not-in-play good character tokens.",
  ),
)),
)

#let isCustom(id) = type(id) == dictionary or id not in roles

#let index(o, prop, default: none) = {
  if type(o) == dictionary {
    o.at(prop, default: default)
  } else if type(o) == str {
    o = lower(o).replace(regex(`[^a-z0-9]`.text), "")

    let tlprop = prop
    if (tlprop == "firstNightReminder") { tlprop = "first" }
    if (tlprop == "otherNightReminder") { tlprop = "other" }

    translations.roles.at(o, default: roles.at(o)).at(tlprop, default: roles.at(o).at(prop, default: default))
  } else {
    panic("Don’t know what to do with this: ", o, prop)
  }
}

#let identifier(id) = index(id, "id")
#let name(id) = utils.unescapeHTML(index(id, "name"))
#let ability(id) = utils.unescapeHTML(index(id, "ability"))
#let team(id) = index(id, "team")
#let edition(id) = index(id, "edition")
#let fnr(id) = utils.unescapeHTML(index(id, "firstNightReminder"))
#let onr(id) = utils.unescapeHTML(index(id, "otherNightReminder"))
#let jinx(id) = index(id, "jinxes")
#let wikilink(id) = if isCustom(id) { "#" } else { "https://wiki.bloodontheclocktower.com/" + index(id, "name") }

#let isTownsfolk(id) = index(id, "team") == "townsfolk"
#let isOutsider(id) = index(id, "team") == "outsider"
#let isMinion(id) = index(id, "team") == "minion"
#let isDemon(id) = index(id, "team") == "demon"
#let isTraveller(id) = index(id, "team") == "traveller"
#let isFabled(id) = index(id, "team") == "fabled"
#let isLoric(id) = index(id, "team") == "loric"
#let isSpecial(id) = id in ("dusk", "minioninfo", "demoninfo", "dawn")

#let cimage(id, width: none, height: none) = {
  let img = if type(id) == dictionary { index(id, "image") }

  if type(img) == array {
    img = img.at(0)
  }

  if (
    (type(img) == str and (img.starts-with("https://") or img.starts-with("http://")))
      or (img == none and type(id) == dictionary)
  ) {
    img = "/icons/generic/" + team(id) + ".webp"
  } else if img == none and type(id) == str {
    if (edition(id) == "special") {
      img = "/icons/" + identifier(id) + ".webp"
    } else {
      img = "/icons/" + edition(id) + "/" + identifier(id) + alignmentSuffix.at(team(id)) + ".webp"
    }
  }

  let is-external = img.starts-with("/external-images/")

  let dy = if (is-external) {
    -1pt * options.iconDisplacement
  } else {
    0pt
  }

  let scaling = if (is-external) {
    (0.1 + options.iconScale) * 100%
  } else {
    100%
  }

  context {
    let w = if (width != none) { width } else { 0pt }
    let h = if (height != none) { height } else { 0pt }
    let approx-size = calc.max(w, h).to-absolute()

    move(
      dy: dy * (approx-size / 36pt),
      scale(
        scaling,
        image(
          img,
          fit: "contain",
          height: if height != none { height } else { auto },
          width: if width != none { width } else { auto },
        ),
      ),
    )
  }
}

#let scriptGet(id, characters) = {
  if isSpecial(id) {
    return id
  }

  characters.find(x => {
    if type(x) == dictionary {
      return x.id == id
    }
    if type(x) == str {
      return x == id
    }
  })
}

#let scriptPos(id, characters) = {
  characters.position(x => {
    if type(x) == dictionary {
      return x.id == id
    }
    if type(x) == str {
      return x == id
    }
  })
}

#let goodBlue = rgb("#0064ac")
#let evilRed = rgb("#760a0d")
#let travellerPurple = rgb("#57184c")
#let fabledgold = rgb("#76614b")
#let loricGreen = rgb("#516c28")

#let nameColor(id) = if isTownsfolk(id) or isOutsider(id) {
  goodBlue
} else if isMinion(id) or isDemon(id) {
  evilRed
} else if isTraveller(id) {
  travellerPurple
} else if isFabled(id) {
  fabledgold
} else if isLoric(id) {
  loricGreen
}

#let boldOMod(string) = {
  // WARNING: This is potentially a security risk, be sure to fully sanitise the input before passing to eval for general scripts

  // A paragraph starting with a digit can be misinterpreted as a numbered list, so escape the number
  let escaped = string.replace(regex("(^\\d)"), m => "\\" + m.captures.at(0))

  // Also escape asterisks, hyphens, and hashes
  escaped = escaped.replace(regex("([\\*\\-\\#])"), m => "\\" + m.captures.at(0))

  // Bold the bracket text
  let bolded = escaped.replace(
    regex("(\[.*?\])"),
    m => (
      "*"
        + m
          .captures
          .at(0)
          .replace(
            regex("([0-9\?X]) ([\w+])"),
            m => m.captures.at(0) + "~" + m.captures.at(1),
          )
        + "*"
    ),
  )

  eval(bolded, mode: "markup")
}

#let renderReminderText(string) = {
  if string == none { string = "" }

  // A paragraph starting with a digit can be misinterpreted as a numbered list, so escape the number
  let escaped = string.replace(regex("(^\\d)"), m => "\\" + m.captures.at(0))

  escaped = escaped.replace(":reminder:", "#box(circle(radius: 0.3em, fill: luma(100)))")
  escaped = escaped.replace(regex("\*(.*?)\*"), x => "#strong[" + x.captures.at(0) + "]")

  escaped = escaped.replace("\n", "\n\n")
  escaped = escaped.replace("\n\t", "- ")

  // If there are any remaining asterisks, escape those too
  escaped = escaped.replace("*", "\*")
  eval(escaped, mode: "markup")
}

#let playerCountTable = {
  let sizeMult = if options.stSheet.compactNightSheet { 1 } else { 1.1 }
  let fontSize = sizeMult * (if options.page.size == "us-letter" { 14pt } else { 13pt }) / options.scaling

  set text(font: "Dumbledor  KERNED 02", size: fontSize)

  let players = upper(translations.keyword.at("player", default: "|Players")).split("|").last()
  let townsfolk = upper(translations.keyword.at("townsfolk", default: "|Townsfolk")).split("|").last()
  let outsiders = upper(translations.keyword.at("outsider", default: "|Outsiders")).split("|").last()
  let minions = upper(translations.keyword.at("minion", default: "|Minions")).split("|").last()
  let demons = upper(translations.keyword.at("demon", default: "|Demons")).split("|").last()

  show table.cell.where(y: 0): set text(fabledgold)
  show table.cell.where(y: 1): set text(goodBlue)
  show table.cell.where(y: 2): set text(goodBlue)
  show table.cell.where(y: 3): set text(evilRed)
  show table.cell.where(y: 4): set text(evilRed)

  show table.cell.where(x: 0): set text(size: 0.75em)

  set align(center)

  block(
    width: auto,
    stroke: 0.5pt + fabledgold,
    inset: 1pt,

    block(
      width: auto,
      stroke: 0.5pt + fabledgold,
      inset: 5pt,
      table(
        columns: 12,
        row-gutter: 0.35em,
        stroke: none,
        align: (x, y) => if x == 0 { right + horizon } else { auto },

        [#players], [5], [6], [7], [8], [9], [10], [11], [12], [13], [14],
        // Explanation:
        // 1. Squash the horizontal and vertical space generated by the plus.
        // 2. Manually position it (necessary since it occupies a 0-width box).
        // I think the baseline usually falls back to -0.5em, but this places it a little
        // low. -0.02em adjustment is about right.
        [15#super(baseline: -0.52em, box(inset: (left: 0.35em), height: 0em, width: 0em, "+"))],

        [#townsfolk], [3], [3], [5], [5], [5], [7], [7], [7], [9], [9], [9],
        [#outsiders], [0], [1], [0], [1], [2], [0], [1], [2], [0], [1], [2],
        [#minions], [1], [1], [1], [1], [1], [2], [2], [2], [3], [3], [3],
        [#demons], [1], [1], [1], [1], [1], [1], [1], [1], [1], [1], [1],
      ),
    ),
  )
}
