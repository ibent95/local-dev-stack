<?php

use Webman\Route;
use app\controller\IndexController;

Route::get('/', [IndexController::class, 'index']);
Route::get('/health', [IndexController::class, 'health']);