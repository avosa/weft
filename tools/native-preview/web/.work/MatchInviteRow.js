import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-match-invite-row weft-hstack",
  style: {
    gap: "var(--weft-space-fine11)",
    "padding-block": "var(--weft-space-fine7)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-fine1)", flex: "1 1 0%", "min-width": "0" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-headline)", color: "var(--weft-color-fg)", "--weft-line-limit": 1 }
};
const _hoisted_4 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 400,
    color: "var(--weft-color-fgMuted)",
    "--weft-line-limit": 1
  }
};
const _hoisted_5 = ["disabled", "aria-disabled", "aria-label"];
const WeftAvatar = { name: "WeftAvatar", render: () => null };
export default _defineComponent({
  __name: "MatchInviteRow",
  props: {
    faceUrl: { type: String, required: false, default: "" },
    name: { type: String, required: true },
    line: { type: String, required: true },
    inviteLabel: { type: String, required: true },
    invited: { type: Boolean, required: false, default: false },
    outlined: { type: Boolean, required: false, default: false }
  },
  emits: ["invite"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(WeftAvatar, {
          url: props.faceUrl,
          name: props.name,
          size: 40,
          ringed: false,
          ringTint: "var(--weft-color-clear)"
        }, null, 8, ["url", "name"]),
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.name), 1),
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.line), 1)
        ]),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("invite")),
          disabled: props.invited,
          "aria-disabled": props.invited,
          style: _normalizeStyle({ "pointer-events": props.invited ? "none" : "auto" }),
          "aria-label": props.inviteLabel
        }, [
          _createElementVNode("span", {
            class: "weft-text",
            style: _normalizeStyle({
              font: "var(--weft-type-callout)",
              "font-weight": 600,
              color: "var(--weft-color-fg)",
              "padding-inline": props.outlined ? "var(--weft-space-md)" : 17,
              height: `${props.outlined ? 44 : 40}px`,
              background: props.outlined ? "var(--weft-color-clear)" : "var(--weft-color-popover)",
              "border-radius": "var(--weft-radius-pill)",
              border: `${1}px solid ${props.outlined ? "var(--weft-color-borderStrong)" : "var(--weft-color-clear)"}`,
              opacity: props.invited ? 0.5 : 1
            })
          }, _toDisplayString(props.inviteLabel), 5)
        ], 12, _hoisted_5)
      ]);
    };
  }
});
