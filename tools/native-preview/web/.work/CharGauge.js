import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, normalizeStyle as _normalizeStyle, createVNode as _createVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
import { ref } from "vue";
const WeftFillRing = { name: "WeftFillRing", render: () => null };
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "CharGauge",
  props: {
    value: { type: Number, required: true },
    ceiling: { type: Number, required: true },
    left: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    const crossed = useWeftLoop("var(--weft-duration-beat)", "once", 0, 0, () => props.value > props.ceiling);
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-char-gauge weft-zstack",
        style: _normalizeStyle({ width: "30px", height: "30px", transform: `scale(${1 + _unref(crossed) * 0.18})` })
      }, [
        _createVNode(WeftFillRing, {
          share: props.value > props.ceiling ? 1 : props.value / props.ceiling,
          tint: props.value > props.ceiling ? "var(--weft-color-danger)" : "var(--weft-color-accent)",
          track: "var(--weft-color-border)",
          thickness: 3,
          style: _normalizeStyle({ "box-shadow": `0 0px 5px ${_unref(crossed) > 0 ? "var(--weft-color-accentGlow)" : "var(--weft-color-clear)"}` })
        }, null, 8, ["share", "tint", "style"]),
        props.value > props.ceiling || props.value >= props.ceiling * 0.88 ? (_openBlock(), _createElementBlock("span", {
          key: 0,
          class: "weft-text",
          style: _normalizeStyle({
            font: "var(--weft-type-micro)",
            "font-weight": 700,
            color: props.value > props.ceiling ? "var(--weft-color-danger)" : "var(--weft-color-irisDeep)",
            "font-variant-numeric": "tabular-nums"
          })
        }, _toDisplayString(props.left), 5)) : _createCommentVNode("v-if", true)
      ], 4);
    };
  }
});
