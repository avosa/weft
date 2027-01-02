import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-zstack",
  style: { "align-items": "flex-end", "justify-content": "flex-start" }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "GlassControl",
  props: {
    mark: { type: String, required: true },
    label: { type: String, required: true },
    off: { type: Boolean, required: false, default: false },
    small: { type: Boolean, required: false, default: false },
    badge: { type: String, required: false, default: "" },
    lime: { type: Boolean, required: false, default: false }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-glass-control weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        "aria-label": props.label
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("div", {
            class: "weft-zstack",
            style: _normalizeStyle({
              width: `${props.small ? 24 : 44}px`,
              height: `${props.small ? 24 : 44}px`,
              background: props.lime ? "var(--weft-color-lime)" : props.off ? "var(--weft-color-coralSoft)" : "var(--weft-color-onMediaPane)",
              "border-radius": "var(--weft-radius-pill)"
            })
          }, [
            _createVNode(Icon, {
              name: props.mark,
              tint: props.lime ? "var(--weft-color-ink)" : "var(--weft-color-onMedia)",
              size: 16
            }, null, 8, ["name", "tint"])
          ], 4),
          !(props.badge.length === 0) ? (_openBlock(), _createElementBlock("span", {
            key: 0,
            class: "weft-text",
            style: _normalizeStyle({
              font: "var(--weft-type-micro)",
              "font-weight": 800,
              color: props.lime ? "var(--weft-color-ink)" : "var(--weft-color-onAccent)",
              "padding-inline": "var(--weft-space-fine5)",
              height: "18px",
              background: props.lime ? "var(--weft-color-onMedia)" : "var(--weft-color-accent)",
              "border-radius": "var(--weft-radius-pill)",
              "align-content": "center"
            })
          }, _toDisplayString(props.badge), 5)) : _createCommentVNode("v-if", true)
        ])
      ], 8, _hoisted_1);
    };
  }
});
