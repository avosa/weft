//! The one stylesheet every generated component leans on.
//!
//! Styling the primitive classes once, rather than per component, is what keeps the markup
//! readable and the design in one place. Container queries make a component adapt to the space
//! its parent gives it rather than to the window.

use emit::Writer;
use ir::WidthClass;

/// The stylesheet, as text.
pub fn sheet() -> String {
    let mut w = Writer::new("  ");
    w.line("/* The primitives, styled once. Every component imports this stylesheet. */");
    w.blank();
    containers(&mut w);
    text(&mut w);
    controls(&mut w);
    leaves(&mut w);
    widths(&mut w);
    motion(&mut w);
    w.finish()
}

/// The stacks and the scrolling containers.
fn containers(w: &mut Writer) {
    w.line(".weft-vstack,");
    w.line(".weft-hstack,");
    w.line(".weft-zstack,");
    w.line(".weft-list,");
    w.line(".weft-scroll {");
    w.indented(|w| {
        w.line("display: flex;");
        w.line("box-sizing: border-box;");
        w.line("min-width: 0;");
    });
    w.line("}");
    w.blank();

    for (class, direction) in [
        (".weft-vstack, .weft-list, .weft-scroll", "column"),
        (".weft-hstack", "row"),
    ] {
        w.line(format!("{class} {{"));
        w.indented(|w| w.line(format!("flex-direction: {direction};")));
        w.line("}");
        w.blank();
    }

    // A stack centres its children across the axis it does not run along, which is what the
    // reference platform does; a browser would stretch a column instead.
    w.line(".weft-hstack, .weft-vstack {");
    w.indented(|w| w.line("align-items: center;"));
    w.line("}");
    w.blank();

    // A grid of equal columns, the count said by the element's own style.
    w.line(".weft-grid {");
    w.indented(|w| {
        w.line("display: grid;");
        w.line("box-sizing: border-box;");
        w.line("min-width: 0;");
        w.line("grid-template-columns: repeat(var(--weft-columns, 2), minmax(0, 1fr));");
    });
    w.line("}");
    w.blank();

    w.line(".weft-zstack {");
    w.indented(|w| {
        w.line("display: grid;");
        w.line("grid-template-areas: 'weft';");
        // A stack of layers centres them, which is what it does on both phones. Left to a grid's
        // own default every layer sat at the top left corner of the box it was given, so a mark
        // on a disc was a mark in the corner of a disc.
        w.line("place-items: center;");
    });
    w.line("}");
    w.blank();
    w.line(".weft-zstack > * {");
    w.indented(|w| {
        w.line("grid-area: weft;");
        // Layers paint in the order they were written. A turned or nudged layer is positioned
        // by the browser's own rules and painted above every plain one whatever the order, so
        // two cards fanned behind a front card painted over its words; positioning every layer
        // puts them all in the one order.
        w.line("position: relative;");
    });
    w.line("}");
    w.blank();

    w.line(".weft-scroll {");
    w.indented(|w| {
        w.line("overflow-y: auto;");
        // A scroll gives way before its neighbours do. A flex child will not shrink below its
        // content unless it is told it may, so a scroll in a column overflowed its parent rather
        // than scrolling, and the rows past the fold could not be reached.
        w.line("min-height: 0;");
        w.line("flex-shrink: 1;");
        w.line("-webkit-overflow-scrolling: touch;");
    });
    w.line("}");
    w.blank();

    w.line(".weft-scroll-across {");
    w.indented(|w| {
        w.line("flex-direction: row;");
        w.line("overflow-x: auto;");
        w.line("overflow-y: hidden;");
    });
    w.line("}");
    w.blank();

    // A scroll that opens on its newest line. The content sits at the far end, and the browser's
    // own anchoring keeps the view there as more arrives — which is what it does by default, and
    // what this says out loud rather than leaving to a default somebody may have turned off.
    w.line(".weft-scroll-newest {");
    w.indented(|w| {
        w.line("justify-content: flex-end;");
        w.line("overflow-anchor: auto;");
    });
    w.line("}");
    w.blank();

    w.line(".weft-scroll-across.weft-scroll-newest {");
    w.indented(|w| w.line("justify-content: flex-end;"));
    w.line("}");
    w.blank();
}

/// Text, and the line limit a component sets on it.
fn text(w: &mut Writer) {
    w.line(".weft-text {");
    w.indented(|w| {
        w.line("display: block;");
        // A size a component states is the whole of it, edge to edge, which is what a stated
        // frame means on both phones. Left to itself the browser would add the space inside the
        // edge on top of the size, and a word told to share its track would overflow it by
        // exactly the padding.
        w.line("box-sizing: border-box;");
        w.line("min-width: 0;");
        // A line limit is a custom property, so one rule covers every component that sets one.
        w.line("overflow-wrap: anywhere;");
    });
    w.line("}");
    w.blank();
    w.line(".weft-text[style*='--weft-line-limit'] {");
    w.indented(|w| {
        w.line("display: -webkit-box;");
        w.line("-webkit-box-orient: vertical;");
        w.line("-webkit-line-clamp: var(--weft-line-limit);");
        w.line("line-clamp: var(--weft-line-limit);");
        w.line("overflow: hidden;");
    });
    w.line("}");
    w.blank();
}

/// The one control, and the states a pointer and a keyboard give it.
fn controls(w: &mut Writer) {
    w.line(".weft-button {");
    w.indented(|w| {
        w.line("display: inline-flex;");
        w.line("align-items: center;");
        w.line("justify-content: center;");
        w.line("box-sizing: border-box;");
        // A control answers over the whole of its own box, which a browser does without being
        // asked. No minimum is written here: one grew the drawing on the other two targets, and
        // a name plate carrying a fifteen-point follow came out fifty tall over a face.
        // Nothing of the browser's own: a control the contract draws wears the contract's
        // shape, not the platform's idea of a button. Left to the user agent a button came out
        // grey and rounded on one browser and square on another, under the very tokens that
        // said what it should look like.
        w.line("appearance: none;");
        w.line("-webkit-appearance: none;");
        w.line("border: 0;");
        w.line("background: none;");
        w.line("font: inherit;");
        w.line("color: inherit;");
        w.line("cursor: pointer;");
        w.line("transition: opacity 120ms ease-in-out;");
    });
    w.line("}");
    w.blank();
    // The one pressed look on every target: the control dims to six tenths while the pointer is
    // down and eases back.
    w.line(".weft-button:active {");
    w.indented(|w| w.line("opacity: 0.6;"));
    w.line("}");
    w.blank();
    // A control that cannot be acted on sits at four tenths on every target.
    w.line(".weft-button:disabled, .weft-button[aria-disabled=\"true\"] {");
    w.indented(|w| {
        w.line("opacity: 0.4;");
        w.line("cursor: default;");
    });
    w.line("}");
    w.blank();
    w.line("@media (hover: hover) {");
    w.indented(|w| {
        w.line(".weft-button:hover {");
        w.indented(|w| w.line("opacity: 0.85;"));
        w.line("}");
    });
    w.line("}");
    w.blank();
    w.line(".weft-button:focus-visible {");
    w.indented(|w| {
        w.line("outline: 2px solid var(--weft-color-accent, currentColor);");
        w.line("outline-offset: 2px;");
    });
    w.line("}");
    w.blank();
}

/// The leaves: space, pictures and rules.
fn leaves(w: &mut Writer) {
    w.line(".weft-spacer {");
    w.indented(|w| {
        w.line("box-sizing: border-box;");
        w.line("flex: 1 1 auto;");
        w.line("min-width: 0;");
    });
    w.line("}");
    w.blank();

    w.line(".weft-image {");
    w.indented(|w| {
        w.line("box-sizing: border-box;");
        w.line("display: block;");
        w.line("max-width: 100%;");
        w.line("object-fit: cover;");
    });
    w.line("}");
    w.blank();

    w.line(".weft-divider {");
    w.indented(|w| {
        w.line("box-sizing: border-box;");
        w.line("border: 0;");
        w.line("border-top: 1px solid var(--weft-color-separator);");
        w.line("margin: 0;");
        w.line("align-self: stretch;");
    });
    w.line("}");
    w.blank();

    // A row whose children wrap at its edge, like words in a paragraph. The browser does this
    // by itself, which is why it is three lines here and a layout of its own on a phone. It takes
    // the width it is offered: hugging its words it sat centred inside a bubble that fills its
    // lane, and every line read as centred text.
    w.line(".weft-flow {");
    w.indented(|w| {
        w.line("box-sizing: border-box;");
        w.line("display: flex;");
        w.line("flex-wrap: wrap;");
        w.line("align-items: baseline;");
        w.line("min-width: 0;");
        w.line("width: 100%;");
    });
    w.line("}");
    w.blank();

    // The waiting mark: twenty points unless sized, inked like a word unless coloured, going
    // round once every 800 milliseconds.
    w.line(".weft-progress {");
    w.indented(|w| {
        w.line("box-sizing: border-box;");
        w.line("flex: none;");
        w.line("width: 20px;");
        w.line("height: 20px;");
        w.line("color: var(--weft-color-ink);");
        w.line("animation: weft-progress 800ms linear infinite;");
    });
    w.line("}");
    w.blank();
    w.line("@keyframes weft-progress {");
    w.indented(|w| w.line("to { transform: rotate(1turn); }"));
    w.line("}");
    w.blank();
}

/// The width classes, read off the window the way every platform reads them.
///
/// A query container was the wrong instrument here twice over: the token is set on the root, which
/// no container can reach, and making every stack a container took size containment with it, so a
/// row that had to size itself to what it held measured as empty.
fn widths(w: &mut Writer) {
    w.line("/* The width classes, off the window, in the same units every platform uses. */");
    for class in WidthClass::ALL {
        if class == WidthClass::Compact {
            continue;
        }
        w.line(format!("@media (min-width: {}px) {{", class.min_width()));
        w.indented(|w| {
            w.line(format!(
                "/* {} begins here; a token written for it is set by weft-tokens.css. */",
                class.as_str()
            ));
            w.line(format!(
                ":root {{ --weft-width-class: '{}'; }}",
                class.as_str()
            ));
        });
        w.line("}");
    }
    w.blank();
}

/// What a reader who asked for less motion gets.
fn motion(w: &mut Writer) {
    w.line("@media (prefers-reduced-motion: reduce) {");
    w.indented(|w| {
        w.line("*, *::before, *::after {");
        w.indented(|w| {
            w.line("animation-duration: 0.01ms !important;");
            w.line("transition-duration: 0.01ms !important;");
        });
        w.line("}");
        // A wait that stood still would read as a stall, so the mark keeps going, as it does on
        // the phones.
        w.line(".weft-progress {");
        w.indented(|w| w.line("animation-duration: 800ms !important;"));
        w.line("}");
    });
    w.line("}");
}
