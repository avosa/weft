import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, createVNode as _createVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)", flex: "1 1 0%", "min-width": "0" }
};
const _hoisted_3 = {
  key: 0,
  class: "weft-text",
  style: {
    font: "var(--weft-type-footnote)",
    color: "var(--weft-color-onMediaFaint)",
    "--weft-line-limit": 1
  }
};
const _hoisted_4 = {
  key: 0,
  class: "weft-text",
  style: {
    font: "var(--weft-type-footnote)",
    "font-weight": 700,
    color: "var(--weft-color-onAccent)",
    "font-variant-numeric": "tabular-nums",
    "padding-inline": "var(--weft-space-fine5)",
    height: "20px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-pill)",
    "align-content": "center"
  }
};
const WeftAvatar = { name: "WeftAvatar", render: () => null };
export default _defineComponent({
  __name: "MatchChatTab",
  props: {
    faceUrl: { type: String, required: false, default: "" },
    hostName: { type: String, required: true },
    name: { type: String, required: true },
    peek: { type: String, required: false, default: "" },
    unread: { type: String, required: false, default: "" },
    on: { type: Boolean, required: false, default: false },
    tint: { type: null, required: true },
    peeks: { type: Boolean, required: false, default: true },
    label: { type: String, required: true }
  },
  emits: ["open"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-match-chat-tab weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("open")),
        style: { width: "100%" },
        "aria-label": props.label
      }, [
        _createElementVNode("div", {
          class: "weft-zstack",
          style: _normalizeStyle({
            "align-items": "flex-start",
            width: "100%",
            height: "46px",
            background: props.on ? "var(--weft-color-surface)" : "var(--weft-color-clear)"
          })
        }, [
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              width: "100%",
              height: "2px",
              background: props.on ? props.tint : "var(--weft-color-clear)",
              "justify-content": "center"
            })
          }, [..._cache[1] || (_cache[1] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4),
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-fine7)",
              "padding-inline": props.peeks ? 11 : "var(--weft-space-xs)",
              width: "100%",
              height: "46px",
              "justify-content": "center"
            })
          }, [
            _createVNode(WeftAvatar, {
              url: props.faceUrl,
              name: props.hostName,
              size: 24,
              ringed: false,
              ringTint: "var(--weft-color-clear)"
            }, null, 8, ["url", "name"]),
            _createElementVNode("div", _hoisted_2, [
              _createElementVNode("span", {
                class: "weft-text",
                style: _normalizeStyle({
                  font: "var(--weft-type-callout)",
                  "font-weight": 600,
                  color: props.on ? "var(--weft-color-onMedia)" : "var(--weft-color-onMediaMuted)",
                  "--weft-line-limit": 1
                })
              }, _toDisplayString(props.name), 5),
              props.peeks ? (_openBlock(), _createElementBlock("span", _hoisted_3, _toDisplayString(props.peek), 1)) : _createCommentVNode("v-if", true)
            ]),
            !(props.unread.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_4, _toDisplayString(props.unread), 1)) : _createCommentVNode("v-if", true)
          ], 4)
        ], 4)
      ], 8, _hoisted_1);
    };
  }
});
