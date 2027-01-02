import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = {
  key: 0,
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 800,
    color: "var(--weft-color-onAccent)",
    "padding-inline": "6px",
    height: "20px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-pill)",
    "align-content": "center"
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "RailRow",
  props: {
    word: { type: String, required: true },
    mark: { type: String, required: true },
    count: { type: String, required: false, default: "" },
    on: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-rail-row weft-hstack",
        style: _normalizeStyle({
          gap: "var(--weft-space-sm)",
          "padding-inline": "14px",
          "padding-block": "11px",
          width: "100%",
          background: props.on ? "var(--weft-color-irisSoft)" : "var(--weft-color-clear)",
          "border-radius": "var(--weft-radius-md)",
          "justify-content": "center"
        })
      }, [
        _createVNode(Icon, {
          name: props.mark,
          tint: props.on ? "var(--weft-color-irisDeep)" : "var(--weft-color-fgMuted)",
          size: 13
        }, null, 8, ["name", "tint"]),
        _createElementVNode("span", {
          class: "weft-text",
          style: _normalizeStyle({
            font: "var(--weft-type-callout)",
            "font-weight": props.on ? 600 : 500,
            color: props.on ? "var(--weft-color-irisDeep)" : "var(--weft-color-fgMuted)",
            "--weft-line-limit": 1
          })
        }, _toDisplayString(props.word), 5),
        _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
        !(props.count.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_1, _toDisplayString(props.count), 1)) : _createCommentVNode("v-if", true)
      ], 4);
    };
  }
});
