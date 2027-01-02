import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, unref as _unref, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
import { t } from "./i18n.ts";
import LivePulse from "./LivePulse.js";
export default _defineComponent({
  __name: "LiveBadge",
  props: {
    small: { type: Boolean, required: false, default: false },
    ground: { type: null, required: false, default: "var(--weft-color-danger)" },
    ringed: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-live-badge weft-hstack",
        style: _normalizeStyle({
          gap: "var(--weft-space-xxs)",
          padding: "var(--weft-space-xxs)",
          background: props.ground,
          "border-radius": "var(--weft-radius-pill)",
          border: `${1}px solid ${props.ringed ? "var(--weft-color-canvas)" : "var(--weft-color-clear)"}`
        })
      }, [
        _createVNode(LivePulse, { name: "video" }),
        _createElementVNode("span", {
          class: "weft-text",
          style: _normalizeStyle({
            font: props.small ? "var(--weft-type-micro)" : "var(--weft-type-caption)",
            color: "var(--weft-color-onAccent)"
          })
        }, _toDisplayString(_unref(t)("live.live")), 5)
      ], 4);
    };
  }
});
