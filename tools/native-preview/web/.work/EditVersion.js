import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)", width: "100%" }
};
const _hoisted_2 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgSubtle)" }
};
const WeftRichText = { name: "WeftRichText", render: () => null };
export default _defineComponent({
  __name: "EditVersion",
  props: {
    now: { type: Boolean, required: false, default: false },
    tag: { type: String, required: true },
    when: { type: String, required: true },
    said: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-edit-version weft-vstack",
        style: _normalizeStyle({
          "align-items": "flex-start",
          gap: "var(--weft-space-xxs)",
          padding: "var(--weft-space-sm)",
          background: props.now ? "var(--weft-color-irisSoft)" : "var(--weft-color-surface2)",
          "border-radius": "var(--weft-radius-md)",
          width: "100%"
        })
      }, [
        _createElementVNode("div", _hoisted_1, [
          _createElementVNode("span", {
            class: "weft-text",
            style: _normalizeStyle({
              font: "var(--weft-type-caption)",
              "font-weight": 800,
              color: props.now ? "var(--weft-color-accent)" : "var(--weft-color-fgMuted)"
            })
          }, _toDisplayString(props.tag), 5),
          _createElementVNode("span", _hoisted_2, _toDisplayString(props.when), 1),
          _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1))
        ]),
        _createVNode(WeftRichText, {
          content: props.said
        }, null, 8, ["content"])
      ], 4);
    };
  }
});
