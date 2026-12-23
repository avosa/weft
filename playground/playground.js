// The playground. It loads the compiler as WebAssembly and asks it to compile whatever is in the
// box, on every keystroke, debounced. Nothing is sent anywhere: the compiler runs in the page.

const encoder = new TextEncoder()
const decoder = new TextDecoder()

/** The compiler, once it has loaded. */
let weft = null

/** Which target's output is on screen. */
let shown = 'ios'

/** The last answer, so switching targets needs no recompile. */
let answer = null

const elements = {
  source: document.querySelector('#source'),
  tokens: document.querySelector('#tokens'),
  tokensDark: document.querySelector('#tokens-dark'),
  adapters: document.querySelector('#adapters'),
  output: document.querySelector('#output code'),
  problems: document.querySelector('#problems'),
  tabs: document.querySelector('#tabs'),
  version: document.querySelector('#version'),
  example: document.querySelector('#example'),
}

const EXAMPLES = {
  'A card': `<script setup lang="ts">
const props = defineProps<{ title: string; detail: string }>()
const emit = defineEmits<{ open: [] }>()
const expanded = ref(false)
</script>

<template>
  <VStack :spacing="space.md" :padding="space.lg" :background="color.surface" width="fill">
    <Text :type="type.headline" :foreground="color.ink">{{ title }}</Text>
    <Text :type="type.body" :foreground="color.inkMuted" :line-limit="expanded ? undefined : 2">
      {{ detail }}
    </Text>
    <Button a11y-label="Open" @tap="emit('open')">
      <Text :type="type.headline" :foreground="color.accent">Open</Text>
    </Button>
  </VStack>
</template>
`,
  'Adapting to width': `<script setup lang="ts">
const props = defineProps<{ title: string }>()
</script>

<template>
  <VStack
    :spacing="{ compact: space.sm, expanded: space.lg }"
    :padding="{ compact: space.md, expanded: space.lg }"
    :background="color.surface"
    width="fill"
  >
    <Adaptive>
      <template #compact><Text :type="type.body">{{ title }}</Text></template>
      <template #expanded>
        <HStack :spacing="space.md">
          <Text :type="type.headline">{{ title }}</Text>
          <Spacer />
          <Text :type="type.body" :foreground="color.inkMuted">wide</Text>
        </HStack>
      </template>
    </Adaptive>
  </VStack>
</template>
`,
  'A list': `<script setup lang="ts">
const props = defineProps<{ names: string[] }>()
const emit = defineEmits<{ pick: [name: string] }>()
</script>

<template>
  <List :spacing="space.sm" :background="color.surface">
    <Button v-for="name in names" :key="name" :a11y-label="name" @tap="emit('pick', name)">
      <Text :type="type.body" :foreground="color.ink">{{ name }}</Text>
    </Button>
  </List>
</template>
`,
  'An error': `<script setup lang="ts">
const props = defineProps<{ title: string }>()
</script>

<template>
  <div class="row">
    <Text>{{ title }}</Text>
  </div>
</template>
`,
}

/**
 * What the module should call the source on screen, which is what picks the reader.
 *
 * This build reads Vue. The Swift and Kotlin readers are tree-sitter grammars written in C, and a
 * browser build has no C compiler that targets WebAssembly, so the command line carries those two
 * and this page does not. Everything else here is the same compiler.
 */
function sourceName() {
  return 'Card.ui.vue'
}

/** Read a length-prefixed answer out of the module's memory. */
function readAnswer() {
  const address = weft.exports.weft_compile(lastLength)
  const length = weft.exports.weft_answer_length()
  const bytes = new Uint8Array(weft.exports.memory.buffer, address, length)
  return decoder.decode(bytes)
}

let lastLength = 0

/** Write a request into the module's memory and compile it. */
function compile(request) {
  const bytes = encoder.encode(JSON.stringify(request))
  const address = weft.exports.weft_reserve(bytes.length)
  new Uint8Array(weft.exports.memory.buffer, address, bytes.length).set(bytes)
  lastLength = bytes.length
  return JSON.parse(readAnswer())
}

/** Compile what is on screen and draw the result. */
function run() {
  if (!weft) return
  answer = compile({
    name: sourceName(),
    source: elements.source.value,
    tokens: elements.tokens.value,
    tokens_dark: elements.tokensDark.value,
    adapters: elements.adapters.value,
    ios_min: '17',
  })
  drawTabs()
  drawOutput()
  drawProblems()
}

/** One button per target that produced something. */
function drawTabs() {
  elements.tabs.replaceChildren()
  for (const output of answer.outputs) {
    const button = document.createElement('button')
    button.type = 'button'
    button.role = 'tab'
    button.textContent = output.target
    button.title = output.describe
    button.setAttribute('aria-selected', String(output.target === shown))
    button.addEventListener('click', () => {
      shown = output.target
      drawTabs()
      drawOutput()
    })
    elements.tabs.append(button)
  }
  if (answer.outputs.length === 0) {
    const note = document.createElement('span')
    note.textContent = 'nothing to write yet'
    elements.tabs.append(note)
  }
}

/** The chosen target's files, the component's own first. */
function drawOutput() {
  const output = answer.outputs.find((candidate) => candidate.target === shown)
  if (!output) {
    elements.output.textContent = answer.failed
      ? 'Fix the problems below, and the output appears here.'
      : ''
    return
  }
  elements.output.textContent = output.files
    .map((file) => `${'='.repeat(4)} ${file.path}\n\n${file.text}`)
    .join('\n')
}

/** Every diagnostic, with the line it points at and the long form underneath. */
function drawProblems() {
  elements.problems.replaceChildren()
  for (const problem of answer.problems) {
    const item = document.createElement('div')
    item.className = `problem ${problem.severity}`

    const head = document.createElement('div')
    head.className = 'head'
    const where = problem.line > 0 ? ` at ${problem.line}:${problem.column}` : ''
    head.textContent = `${problem.severity}[${problem.code}]${where}: ${problem.message}`
    item.append(head)

    if (problem.help) {
      const help = document.createElement('div')
      help.className = 'help'
      help.textContent = `help: ${problem.help}`
      item.append(help)
    }

    const details = document.createElement('details')
    const summary = document.createElement('summary')
    summary.textContent = `weft explain ${problem.code}`
    const explain = document.createElement('pre')
    explain.textContent = problem.explain
    details.append(summary, explain)
    item.append(details)

    elements.problems.append(item)
  }
}

/** Wait for typing to stop before compiling, so a keystroke is never slower than the typing. */
function debounce(run, wait) {
  let timer = 0
  return () => {
    clearTimeout(timer)
    timer = setTimeout(run, wait)
  }
}

async function load() {
  const response = await fetch('weft.wasm')
  const { instance } = await WebAssembly.instantiateStreaming(response, {})
  weft = instance

  // The version comes back through the same buffer as an answer.
  const address = instance.exports.weft_version()
  const length = instance.exports.weft_answer_length()
  elements.version.textContent = decoder.decode(
    new Uint8Array(instance.exports.memory.buffer, address, length),
  )

  for (const name of Object.keys(EXAMPLES)) {
    const option = document.createElement('option')
    option.value = name
    option.textContent = name
    elements.example.append(option)
  }
  elements.example.addEventListener('change', () => {
    elements.source.value = EXAMPLES[elements.example.value]
    run()
  })

  elements.source.value = EXAMPLES['A card']
  const listen = debounce(run, 120)
  for (const element of [
    elements.source,
    elements.tokens,
    elements.tokensDark,
    elements.adapters,
  ]) {
    element.addEventListener('input', listen)
  }
  run()
}

load().catch((error) => {
  elements.version.textContent = 'failed to load'
  const item = document.createElement('div')
  item.className = 'problem error'
  item.textContent = `The compiler did not load: ${error}`
  elements.problems.append(item)
})
