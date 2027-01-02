import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, normalizeStyle as _normalizeStyle } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-vstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-sm)",
    padding: "var(--weft-space-md)",
    width: "100%",
    background: "var(--weft-color-surface2)",
    "border-radius": "var(--weft-radius-lg)"
  }
};
const _hoisted_3 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-sm)", width: "100%" }
};
const _hoisted_4 = {
  class: "weft-zstack",
  style: { "align-items": "flex-end", "justify-content": "flex-end" }
};
const _hoisted_5 = {
  class: "weft-zstack",
  style: {
    width: "18px",
    height: "18px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_6 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xxs)" }
};
const _hoisted_7 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 600, color: "var(--weft-color-fg)" }
};
const _hoisted_8 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_9 = {
  key: 0,
  class: "weft-text",
  style: {
    font: "var(--weft-type-micro)",
    "font-weight": 700,
    color: "var(--weft-color-irisDeep)",
    "padding-inline": "var(--weft-space-xs)",
    height: "22px",
    background: "var(--weft-color-accentSubtle)",
    "border-radius": "var(--weft-radius-pill)",
    "align-content": "center"
  }
};
const _hoisted_10 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-headline)", color: "var(--weft-color-fg)", "--weft-line-limit": 2 }
};
const _hoisted_11 = ["aria-label"];
const LiveRingAvatar = { name: "LiveRingAvatar", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "ComingNotice",
  props: {
    hostName: { type: String, required: true },
    photoUrl: { type: [String, null], required: false },
    said: { type: String, required: true },
    when: { type: String, required: false, default: "" },
    away: { type: String, required: false, default: "" },
    title: { type: String, required: false, default: "" },
    reminded: { type: Boolean, required: false, default: false },
    mine: { type: Boolean, required: false, default: false },
    tellWord: { type: String, required: false, default: "" },
    tellingWord: { type: String, required: false, default: "" },
    bellLabel: { type: String, required: false, default: "" }
  },
  emits: ["open", "bell"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-coming-notice weft-button",
        type: "button",
        onClick: _cache[1] || (_cache[1] = ($event) => emit("open")),
        style: { width: "100%" },
        "aria-label": props.said
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("div", _hoisted_3, [
            _createElementVNode("div", _hoisted_4, [
              _createVNode(LiveRingAvatar, {
                url: props.photoUrl,
                name: props.hostName
              }, null, 8, ["url", "name"]),
              _createElementVNode("div", _hoisted_5, [
                _createVNode(Icon, {
                  name: "clock",
                  tint: "var(--weft-color-onAccent)",
                  size: 10
                })
              ])
            ]),
            _createElementVNode("div", _hoisted_6, [
              _createElementVNode("span", _hoisted_7, _toDisplayString(props.said), 1),
              !(props.when.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_8, _toDisplayString(props.when), 1)) : _createCommentVNode("v-if", true)
            ]),
            _cache[2] || (_cache[2] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
            !(props.away.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_9, _toDisplayString(props.away), 1)) : _createCommentVNode("v-if", true)
          ]),
          !(props.title.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_10, _toDisplayString(props.title), 1)) : _createCommentVNode("v-if", true),
          !props.mine && !(props.tellWord.length === 0) ? (_openBlock(), _createElementBlock("button", {
            key: 1,
            class: "weft-button",
            type: "button",
            onClick: _cache[0] || (_cache[0] = ($event) => emit("bell")),
            "aria-label": props.bellLabel
          }, [
            _createElementVNode("div", {
              class: "weft-hstack",
              style: _normalizeStyle({
                gap: "var(--weft-space-xs)",
                "padding-inline": "var(--weft-space-sm)",
                height: "32px",
                background: props.reminded ? "var(--weft-color-accent)" : "var(--weft-color-accentSubtle)",
                "border-radius": "var(--weft-radius-pill)"
              })
            }, [
              _createVNode(Icon, {
                name: "bell",
                tint: props.reminded ? "var(--weft-color-onAccent)" : "var(--weft-color-accent)",
                size: 14
              }, null, 8, ["tint"]),
              _createElementVNode("span", {
                class: "weft-text",
                style: _normalizeStyle({
                  font: "var(--weft-type-caption)",
                  "font-weight": 600,
                  color: props.reminded ? "var(--weft-color-onAccent)" : "var(--weft-color-accent)"
                })
              }, _toDisplayString(props.reminded ? props.tellingWord : props.tellWord), 5)
            ], 4)
          ], 8, _hoisted_11)) : _createCommentVNode("v-if", true)
        ])
      ], 8, _hoisted_1);
    };
  }
});
