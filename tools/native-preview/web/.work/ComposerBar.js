import { renderSlot as _renderSlot, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue"

const _hoisted_1 = {
  class: "weft-composer-bar weft-vstack",
  style: { 'gap': 'var(--weft-space-xs)', 'padding': 'var(--weft-space-sm)', 'width': '100%' }
}
const _hoisted_2 = {
  class: "weft-hstack",
  style: { 'align-items': 'flex-end', 'gap': 'var(--weft-space-sm)', 'width': '100%' }
}
const _hoisted_3 = {
  class: "weft-hstack",
  style: { 'gap': 'var(--weft-space-none)', 'flex': '1 1 0%', 'min-width': '0', 'justify-content': 'center' }
}

export function render(_ctx, _cache) {
  return (_openBlock(), _createElementBlock("div", _hoisted_1, [
    _renderSlot(_ctx.$slots, "suggestions"),
    _renderSlot(_ctx.$slots, "banner"),
    _renderSlot(_ctx.$slots, "preview"),
    _createElementVNode("div", _hoisted_2, [
      _renderSlot(_ctx.$slots, "attach"),
      _createElementVNode("div", _hoisted_3, [
        _renderSlot(_ctx.$slots, "field")
      ]),
      _renderSlot(_ctx.$slots, "send")
    ])
  ]))
}
export default { render }
