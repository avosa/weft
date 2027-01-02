import { defineComponent as _defineComponent } from "vue";
import { renderSlot as _renderSlot, createVNode as _createVNode, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-zstack",
  style: { "align-items": "flex-end", "justify-content": "flex-end" }
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xxs)" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-fg)" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgSubtle)" }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "MoneyNoteRow",
  props: {
    said: { type: String, required: true },
    when: { type: String, required: true },
    asking: { type: Boolean, required: false, default: false },
    read: { type: Boolean, required: false, default: false },
    clearLabel: { type: String, required: true }
  },
  emits: ["clear"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-money-note-row weft-hstack",
        style: _normalizeStyle({
          "align-items": "flex-start",
          gap: "var(--weft-space-sm)",
          "justify-content": "flex-start",
          padding: "var(--weft-space-sm)",
          background: props.read ? "var(--weft-color-clear)" : "var(--weft-color-irisSoft)",
          "border-radius": "var(--weft-radius-md)",
          "padding-inline": "var(--weft-space-xs)",
          width: "100%"
        })
      }, [
        _createElementVNode("div", _hoisted_1, [
          _renderSlot(_ctx.$slots, "face"),
          _createElementVNode("div", {
            class: "weft-zstack",
            style: _normalizeStyle({
              width: "22px",
              height: "22px",
              background: props.asking ? "var(--weft-color-accent)" : "var(--weft-color-success)",
              "border-radius": "var(--weft-radius-pill)",
              border: `${2.5}px solid ${"var(--weft-color-surface)"}`,
              transform: "translate(4px, 4px)"
            })
          }, [
            _createVNode(Icon, {
              name: "dollar",
              tint: "var(--weft-color-onAccent)",
              size: 11
            })
          ], 4)
        ]),
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.said), 1),
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.when), 1)
        ]),
        _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
        _renderSlot(_ctx.$slots, "clear")
      ], 4);
    };
  }
});
