import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const WeftAvatar = { name: "WeftAvatar", render: () => null };
export default _defineComponent({
  __name: "StandingRow",
  props: {
    place: { type: String, required: true },
    faceUrl: { type: String, required: false, default: "" },
    name: { type: String, required: true },
    total: { type: String, required: true },
    me: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-standing-row weft-hstack",
        style: _normalizeStyle({
          gap: "var(--weft-space-fine11)",
          "padding-inline": "var(--weft-space-sm)",
          height: "42px",
          width: "100%",
          background: props.me ? "var(--weft-color-accent)" : "var(--weft-color-clear)",
          "border-radius": "var(--weft-radius-pill)",
          "justify-content": "center"
        }),
        role: "group"
      }, [
        _createElementVNode("span", {
          class: "weft-text",
          style: _normalizeStyle({
            font: "var(--weft-type-callout)",
            "font-weight": 700,
            color: props.me ? "var(--weft-color-ink)" : "var(--weft-color-fg)",
            "font-variant-numeric": "tabular-nums",
            "align-items": "flex-start",
            width: "18px",
            flex: "none",
            "text-align": "center"
          })
        }, _toDisplayString(props.place), 5),
        _createVNode(WeftAvatar, {
          url: props.faceUrl,
          name: props.name,
          size: 28,
          ringed: false,
          ringTint: "var(--weft-color-clear)"
        }, null, 8, ["url", "name"]),
        _createElementVNode("span", {
          class: "weft-text",
          style: _normalizeStyle({
            font: "var(--weft-type-headline)",
            "font-weight": 600,
            color: props.me ? "var(--weft-color-ink)" : "var(--weft-color-fg)",
            "--weft-line-limit": 1,
            "align-items": "flex-start",
            flex: "1 1 0%",
            "min-width": "0",
            "text-align": "center"
          })
        }, _toDisplayString(props.name), 5),
        _createElementVNode("span", {
          class: "weft-text",
          style: _normalizeStyle({
            font: "var(--weft-type-headline)",
            "font-weight": 700,
            color: props.me ? "var(--weft-color-ink)" : "var(--weft-color-fg)",
            "font-variant-numeric": "tabular-nums"
          })
        }, _toDisplayString(props.total), 5)
      ], 4);
    };
  }
});
