package com.example.vaadin;

import com.vaadin.flow.component.dependency.JavaScript;
import com.vaadin.flow.component.dependency.StyleSheet;
import com.vaadin.flow.component.page.AppShellConfigurator;
import com.vaadin.flow.component.page.Inline;
import com.vaadin.flow.server.AppShellSettings;

// Global bootstrap: shared stylesheet/script live under
// src/main/resources/META-INF/resources/static and are served from /static.
@StyleSheet("context://static/css/style.css")
@JavaScript("context://static/js/app.js")
public class AppShell implements AppShellConfigurator {

    @Override
    public void configurePage(AppShellSettings settings) {
        settings.setPageTitle("web-template-vaadin · web starter");
        settings.addMetaTag("description",
                "A minimal Vaadin Flow starter: server-side Java components, an external stylesheet and vanilla JavaScript.");
        settings.addFavIcon("icon", "static/favicon.svg", "any");
        // Apply a saved theme before first paint so there is no flash.
        settings.addInlineWithContents(Inline.Position.PREPEND,
                "try { const theme = localStorage.getItem('theme'); if (theme === 'light' || theme === 'dark') { document.documentElement.dataset.theme = theme; } } catch (_) {}",
                Inline.Wrapping.JAVASCRIPT);
    }
}
