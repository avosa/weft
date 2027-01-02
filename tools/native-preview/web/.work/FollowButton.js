import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, withCtx as _withCtx, createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const WeftGlassCapsule = { name: "WeftGlassCapsule", render: () => null };
export default _defineComponent({
  __name: "FollowButton",
  props: {
    word: { type: String, required: true },
    following: { type: Boolean, required: false, default: false }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-follow-button weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        "aria-label": props.word
      }, [
        _createVNode(WeftGlassCapsule, {
          overMedia: false,
          lit: props.following ? "var(--weft-color-clear)" : "var(--weft-color-accent)"
        }, {
          default: _withCtx(() => [
            _createElementVNode("span", {
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-footnote)",
                "font-weight": 600,
                color: props.following ? "var(--weft-color-fg)" : "var(--weft-color-onAccent)",
                "padding-block": "var(--weft-space-xs)",
                "padding-inline": "var(--weft-space-lg)"
              })
            }, _toDisplayString(props.word), 5)
          ]),
          _: 1
        }, 8, ["lit"])
      ], 8, _hoisted_1);
    };
  }
});
