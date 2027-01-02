import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, Fragment as _Fragment, createVNode as _createVNode } from "vue";
const _hoisted_1 = {
  class: "weft-match-start-sheet weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)", width: "100%" }
};
const _hoisted_2 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 600,
    color: "var(--weft-color-fgMuted)",
    "padding-top": "var(--weft-space-fine15)",
    "padding-bottom": "var(--weft-space-fine7)"
  }
};
const _hoisted_3 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-snug)", width: "100%", "justify-content": "center" }
};
const _hoisted_4 = ["aria-label"];
const _hoisted_5 = ["aria-label"];
const _hoisted_6 = ["aria-label"];
const _hoisted_7 = ["aria-label"];
const _hoisted_8 = {
  key: 0,
  class: "weft-text",
  style: {
    font: "var(--weft-type-footnote)",
    color: "var(--weft-color-fgMuted)",
    width: "100%",
    "padding-top": "var(--weft-space-sm)",
    "text-align": "center"
  }
};
const _hoisted_9 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    color: "var(--weft-color-fg)",
    "padding-top": "var(--weft-space-lg)",
    "padding-bottom": "var(--weft-space-fine7)"
  }
};
const _hoisted_10 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-snug)", width: "100%", "justify-content": "center" }
};
const _hoisted_11 = ["aria-label"];
const _hoisted_12 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-footnote)",
    "font-weight": 600,
    color: "var(--weft-color-fg)",
    width: "100%",
    height: "42px",
    background: "var(--weft-color-popover)",
    "border-radius": "var(--weft-radius-pill)",
    "text-align": "center",
    "align-content": "center"
  }
};
const _hoisted_13 = ["aria-label"];
const _hoisted_14 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-footnote)",
    "font-weight": 600,
    color: "var(--weft-color-fg)",
    width: "100%",
    height: "42px",
    background: "var(--weft-color-popover)",
    "border-radius": "var(--weft-radius-pill)",
    "text-align": "center",
    "align-content": "center"
  }
};
const _hoisted_15 = ["aria-label"];
const _hoisted_16 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-footnote)",
    "font-weight": 600,
    color: "var(--weft-color-fg)",
    width: "100%",
    height: "42px",
    background: "var(--weft-color-popover)",
    "border-radius": "var(--weft-radius-pill)",
    "text-align": "center",
    "align-content": "center"
  }
};
const _hoisted_17 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 600,
    color: "var(--weft-color-fgMuted)",
    "padding-top": "var(--weft-space-lg)",
    "padding-bottom": "var(--weft-space-fine3)"
  }
};
const _hoisted_18 = ["aria-label"];
const _hoisted_19 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-fine10)", width: "100%", height: "48px", "justify-content": "center" }
};
const _hoisted_20 = {
  class: "weft-zstack",
  style: {
    width: "36px",
    flex: "none",
    height: "36px",
    background: "var(--weft-color-surface2)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_21 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 600,
    color: "var(--weft-color-fg)",
    "align-items": "flex-start",
    flex: "1 1 0%",
    "min-width": "0",
    "text-align": "center"
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "MatchStartSheet",
  props: {
    lengthLabel: { type: String, required: true },
    threeLabel: { type: String, required: true },
    fiveLabel: { type: String, required: true },
    tenLabel: { type: String, required: true },
    seconds: { type: Number, required: false, default: 300 },
    findLabel: { type: String, required: true },
    searching: { type: Boolean, required: false, default: false },
    stopLabel: { type: String, required: true },
    searchingLine: { type: String, required: true },
    ended: { type: Boolean, required: false, default: false },
    endedTitle: { type: String, required: true },
    keepLookingLabel: { type: String, required: true },
    practiceLabel: { type: String, required: true },
    inviteLabel: { type: String, required: true },
    inviteHeading: { type: String, required: true },
    askLabel: { type: String, required: true }
  },
  emits: ["seconds", "find", "keepLooking", "practice", "invite", "ask"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.lengthLabel), 1),
        _createElementVNode("div", _hoisted_3, [
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[0] || (_cache[0] = ($event) => emit("seconds", 180)),
            style: { flex: "1 1 0%", "min-width": "0" },
            "aria-label": props.threeLabel
          }, [
            _createElementVNode("span", {
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-callout)",
                "font-weight": 600,
                color: props.seconds === 180 ? "var(--weft-color-ink)" : "var(--weft-color-fg)",
                "--weft-line-limit": 1,
                "padding-inline": "var(--weft-space-xs)",
                width: "100%",
                height: "42px",
                background: props.seconds === 180 ? "var(--weft-color-onMedia)" : "var(--weft-color-popover)",
                "border-radius": "var(--weft-radius-pill)",
                "text-align": "center",
                "align-content": "center"
              })
            }, _toDisplayString(props.threeLabel), 5)
          ], 8, _hoisted_4),
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[1] || (_cache[1] = ($event) => emit("seconds", 300)),
            style: { flex: "1 1 0%", "min-width": "0" },
            "aria-label": props.fiveLabel
          }, [
            _createElementVNode("span", {
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-callout)",
                "font-weight": 600,
                color: props.seconds === 300 ? "var(--weft-color-ink)" : "var(--weft-color-fg)",
                "--weft-line-limit": 1,
                "padding-inline": "var(--weft-space-xs)",
                width: "100%",
                height: "42px",
                background: props.seconds === 300 ? "var(--weft-color-onMedia)" : "var(--weft-color-popover)",
                "border-radius": "var(--weft-radius-pill)",
                "text-align": "center",
                "align-content": "center"
              })
            }, _toDisplayString(props.fiveLabel), 5)
          ], 8, _hoisted_5),
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[2] || (_cache[2] = ($event) => emit("seconds", 600)),
            style: { flex: "1 1 0%", "min-width": "0" },
            "aria-label": props.tenLabel
          }, [
            _createElementVNode("span", {
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-callout)",
                "font-weight": 600,
                color: props.seconds === 600 ? "var(--weft-color-ink)" : "var(--weft-color-fg)",
                "--weft-line-limit": 1,
                "padding-inline": "var(--weft-space-xs)",
                width: "100%",
                height: "42px",
                background: props.seconds === 600 ? "var(--weft-color-onMedia)" : "var(--weft-color-popover)",
                "border-radius": "var(--weft-radius-pill)",
                "text-align": "center",
                "align-content": "center"
              })
            }, _toDisplayString(props.tenLabel), 5)
          ], 8, _hoisted_6)
        ]),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[3] || (_cache[3] = ($event) => emit("find")),
          style: { "padding-top": "var(--weft-space-lg)", width: "100%" },
          "aria-label": props.searching ? props.stopLabel : props.findLabel
        }, [
          _createElementVNode("span", {
            class: "weft-text",
            style: _normalizeStyle({
              font: "var(--weft-type-callout)",
              "font-weight": 700,
              color: props.searching ? "var(--weft-color-fg)" : "var(--weft-color-ink)",
              width: "100%",
              height: "50px",
              background: props.searching ? "var(--weft-color-popover)" : "var(--weft-color-accent)",
              "border-radius": "var(--weft-radius-pill)",
              "text-align": "center",
              "align-content": "center"
            })
          }, _toDisplayString(props.searching ? props.stopLabel : props.findLabel), 5)
        ], 8, _hoisted_7),
        props.searching ? (_openBlock(), _createElementBlock("span", _hoisted_8, _toDisplayString(props.searchingLine), 1)) : _createCommentVNode("v-if", true),
        props.ended ? (_openBlock(), _createElementBlock(_Fragment, { key: 1 }, [
          _createElementVNode("span", _hoisted_9, _toDisplayString(props.endedTitle), 1),
          _createElementVNode("div", _hoisted_10, [
            _createElementVNode("button", {
              class: "weft-button",
              type: "button",
              onClick: _cache[4] || (_cache[4] = ($event) => emit("keepLooking")),
              style: { flex: "1 1 0%", "min-width": "0" },
              "aria-label": props.keepLookingLabel
            }, [
              _createElementVNode("span", _hoisted_12, _toDisplayString(props.keepLookingLabel), 1)
            ], 8, _hoisted_11),
            _createElementVNode("button", {
              class: "weft-button",
              type: "button",
              onClick: _cache[5] || (_cache[5] = ($event) => emit("practice")),
              style: { flex: "1 1 0%", "min-width": "0" },
              "aria-label": props.practiceLabel
            }, [
              _createElementVNode("span", _hoisted_14, _toDisplayString(props.practiceLabel), 1)
            ], 8, _hoisted_13),
            _createElementVNode("button", {
              class: "weft-button",
              type: "button",
              onClick: _cache[6] || (_cache[6] = ($event) => emit("invite")),
              style: { flex: "1 1 0%", "min-width": "0" },
              "aria-label": props.inviteLabel
            }, [
              _createElementVNode("span", _hoisted_16, _toDisplayString(props.inviteLabel), 1)
            ], 8, _hoisted_15)
          ])
        ], 64)) : _createCommentVNode("v-if", true),
        _createElementVNode("span", _hoisted_17, _toDisplayString(props.inviteHeading), 1),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[7] || (_cache[7] = ($event) => emit("ask")),
          style: { width: "100%" },
          "aria-label": props.askLabel
        }, [
          _createElementVNode("div", _hoisted_19, [
            _createElementVNode("div", _hoisted_20, [
              _createVNode(Icon, {
                name: "plus",
                tint: "var(--weft-color-fgMuted)",
                size: 14
              })
            ]),
            _createElementVNode("span", _hoisted_21, _toDisplayString(props.askLabel), 1),
            _createVNode(Icon, {
              name: "chevron-right",
              tint: "var(--weft-color-fgMuted)",
              size: 12
            })
          ])
        ], 8, _hoisted_18)
      ]);
    };
  }
});
