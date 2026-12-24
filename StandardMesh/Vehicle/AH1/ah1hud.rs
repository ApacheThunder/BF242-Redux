subshader "ah1hud_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	materialSpecular 0.572549 0.572549 0.572549;
	materialSpecularPower 12.5;
	transparent true;
	envmap false;
	blendSrc sourceAlpha; 
	blendDest one;
	depthWrite true;
	alphaTestRef 0.7;
	texture "texture/Vehicle/Huds/ah1z_gunnercross";
}

