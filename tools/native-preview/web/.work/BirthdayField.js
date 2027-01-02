import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createVNode as _createVNode, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode } from "vue";
const _hoisted_1 = {
  class: "weft-birthday-field weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xs)", width: "100%" }
};
const _hoisted_2 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-headline)", color: "var(--weft-color-fg)" }
};
const _hoisted_3 = ["aria-label"];
const _hoisted_4 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-sm)",
    width: "100%",
    height: "56px",
    "padding-inline": "var(--weft-space-md)",
    background: "var(--weft-color-surface)",
    "border-radius": "var(--weft-radius-pill)",
    border: "1px solid var(--weft-color-border)",
    "justify-content": "center"
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "BirthdayField",
  props: {
    said: { type: String, required: true },
    heading: { type: String, required: false, default: "" },
    chosen: { type: Boolean, required: false, default: false },
    label: { type: String, required: false, default: "" }
  },
  emits: ["open"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        !(props.heading.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_2, _toDisplayString(props.heading), 1)) : _createCommentVNode("v-if", true),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("open")),
          style: { width: "100%" },
          "aria-label": props.label
        }, [
          _createElementVNode("div", _hoisted_4, [
            _createVNode(Icon, {
              name: "calendar",
              tint: "var(--weft-color-fg)",
              size: 18
            }),
            _createElementVNode("span", {
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-body)",
                "font-weight": props.chosen ? 600 : 400,
                color: props.chosen ? "var(--weft-color-fg)" : "var(--weft-color-fgMuted)"
              })
            }, _toDisplayString(props.said), 5),
            _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
            _createVNode(Icon, {
              name: "chevron-down",
              tint: "var(--weft-color-fgSubtle)",
              size: 12
            })
          ])
        ], 8, _hoisted_3)
      ]);
    };
  }
});
