import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
export default _defineComponent({
  __name: "ProgressBar",
  props: {
    share: { type: Number, required: true },
    label: { type: String, required: true },
    thickness: { type: Number, required: false, default: 8 },
    overMedia: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-progress-bar weft-zstack",
        style: { "align-items": "flex-start", width: "100%" },
        "aria-label": props.label
      }, [
        _createElementVNode("div", {
          class: "weft-zstack",
          style: _normalizeStyle({
            width: "100%",
            height: `${props.thickness}px`,
            background: props.overMedia ? "var(--weft-color-onMediaDim)" : "var(--weft-color-surface2)",
            "border-radius": "var(--weft-radius-pill)"
          })
        }, [..._cache[0] || (_cache[0] = [
          _createElementVNode("div", { class: "weft-spacer" }, null, -1)
        ])], 4),
        _createElementVNode("div", {
          class: "weft-zstack",
          style: _normalizeStyle({
            width: `${props.share * 100}%`,
            height: `${props.thickness}px`,
            background: props.overMedia ? "var(--weft-color-onMedia)" : "var(--weft-gradient-pool)",
            "border-radius": "var(--weft-radius-pill)"
          })
        }, [..._cache[1] || (_cache[1] = [
          _createElementVNode("div", { class: "weft-spacer" }, null, -1)
        ])], 4)
      ], 8, _hoisted_1);
    };
  }
});
