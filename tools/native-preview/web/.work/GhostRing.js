import { createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue"

const _hoisted_1 = {
  class: "weft-ghost-ring weft-zstack",
  style: {
      'width': 'var(--weft-space-xl)',
      'height': 'var(--weft-space-xl)',
      'background': 'var(--weft-color-surface2)',
      'border-radius': 'var(--weft-radius-pill)'
    }
}

export function render(_ctx, _cache) {
  return (_openBlock(), _createElementBlock("div", _hoisted_1, [...(_cache[0] || (_cache[0] = [
    _createElementVNode("div", {
      class: "weft-vstack",
      style: {
        'width': '9px',
        'height': '9px',
        'background': 'var(--weft-color-surface)',
        'border-radius': 'var(--weft-radius-pill)',
        'justify-content': 'center'
      }
    }, [
      _createElementVNode("div", { class: "weft-spacer" })
    ], -1 /* CACHED */)
  ]))]))
}
export default { render }
